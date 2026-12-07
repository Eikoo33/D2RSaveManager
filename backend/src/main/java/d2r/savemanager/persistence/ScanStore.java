package d2r.savemanager.persistence;

import java.io.IOException;
import java.io.InputStream;
import java.util.Properties;
import java.time.Instant;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.data.domain.Page;
import org.springframework.data.domain.PageRequest;
import org.springframework.data.domain.Sort;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import d2r.savemanager.describe.DescribedItem;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.OwnerSource;
import d2r.savemanager.library.ScanListener;
import d2r.savemanager.library.ScanResult;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.ParsedItem;
import d2r.savemanager.parser.ParsedItem.Stat;
import jakarta.persistence.EntityManager;
import jakarta.persistence.PersistenceContext;
import tools.jackson.databind.json.JsonMapper;

/**
 * Enregistre en base tout ce que chaque scan a lu dans les sauvegardes, fichier par fichier : la fiche du
 * personnage ou du coffre, les onglets du coffre, chaque objet (potions, piles vides et objets sertis compris) et
 * ses stats brutes. Seuls les fichiers nouveaux ou modifiés depuis le dernier enregistrement sont réécrits, et
 * ceux qui ont disparu (supprimés, déplacés) sont retirés. Tout est réécrit si le dossier, une des deux langues ou
 * la version de l'application a changé. Chaque scan est historisé dans {@code scan_run}.
 */
@Service
public class ScanStore implements ScanListener {

    private static final Logger LOG = LoggerFactory.getLogger(ScanStore.class);
    private static final int BATCH = 500;
    private static final int HISTORY = 2000;
    /**
     * à incrémenter quand ce qui est écrit en base change (colonnes, description des objets…) sans changement de
     * version de l'application : la base sera entièrement réécrite au prochain scan
     */
    private static final int FORMAT = 1;
    private static final String BUILD = buildStamp(
            ScanStore.class.getResourceAsStream("/META-INF/maven/d2r/d2r-save-manager/pom.properties"));

    /** injecté par Spring ; package-private pour que les tests le fournissent sans Spring */
    @PersistenceContext
    EntityManager em;

    private final ScanRunRepository runs;
    private final ItemDescriber describer;
    private final GameData data;
    private final JsonMapper json = JsonMapper.builder().build();
    /** entités en attente depuis le dernier flush */
    private int pending;

    public ScanStore(ScanRunRepository runs, ItemDescriber describer, GameData data) {
        this.runs = runs;
        this.describer = describer;
        this.data = data;
    }

    @Override
    @Transactional
    public void onScan(ScanResult r) {
        String root = r.root().toString();
        String lang = r.language().name().toLowerCase();
        String itemLang = r.itemLanguage().name().toLowerCase();
        // dernier scan qui a écrit en base : même dossier, mêmes langues, même version → mise à jour fichier par fichier
        boolean full = runs.findTopByChangedTrueOrderByIdDesc()
                .map(last -> !root.equals(last.getSavesDir()) || !lang.equals(last.getLanguage())
                        || !itemLang.equals(last.getItemLanguage()) || !BUILD.equals(last.getBuild()))
                .orElse(true);
        int errors = (int) (r.characters().stream().filter(c -> c.error() != null).count()
                + r.stashes().stream().filter(s -> s.error() != null).count());
        ScanRun run = new ScanRun(Instant.ofEpochMilli(r.startedAt()), r.durationMs(), r.trigger(), root, lang,
                itemLang, BUILD, r.fingerprint(), r.characters().size(), r.stashes().size(), r.items().size(), errors);
        em.persist(run);
        em.flush();
        long scanId = run.getId();

        long start = System.currentTimeMillis();
        Map<String, String> stored = new HashMap<>();
        if (full) {
            for (String entity : List.of("ItemStatEntity", "ItemEntity", "StashTabEntity", "CharacterEntity",
                    "StashEntity", "SaveFileEntity")) {
                em.createQuery("delete from " + entity).executeUpdate();
            }
        } else {
            for (Object[] row : em.createQuery("select f.ownerId, f.signature from SaveFileEntity f", Object[].class)
                    .getResultList()) {
                stored.put((String) row[0], (String) row[1]);
            }
        }
        pending = 0;
        Details details = new Details();
        // erreurs de lecture d'abord : ce sont les lignes les plus utiles si le détail est tronqué
        r.characters().stream().filter(c -> c.error() != null).forEach(c -> details.add("ERROR", c.id(), c.error()));
        r.stashes().stream().filter(s -> s.error() != null).forEach(s -> details.add("ERROR", s.id(), s.error()));
        int written = 0;
        int itemRows = 0;
        for (OwnerSource source : r.sources()) {
            String signature = stored.remove(source.ownerId());
            if (signature != null && signature.equals(source.signature())) {
                continue; // fichier inchangé depuis son dernier enregistrement
            }
            if (signature != null) {
                deleteOwner(source.ownerId());
            }
            itemRows += insertOwner(source, r.language(), r.itemLanguage(), scanId);
            written++;
            details.add(full ? "REWRITTEN" : signature == null ? "NEW" : "MODIFIED", source.ownerId(), null);
        }
        // fichiers disparus : supprimés, ou déplacés (ils réapparaissent alors sous leur nouvel identifiant)
        for (String ownerId : stored.keySet()) {
            deleteOwner(ownerId);
            details.add("REMOVED", ownerId, null);
        }
        em.flush();
        em.clear();
        run.written(written, stored.size());
        run.detail(r.reparsedFiles(), r.cachedFiles(), full, details.text());
        em.merge(run);

        if (run.isChanged()) {
            LOG.info("Scan {} ({}) enregistré en base{} : {} fichiers réécrits ({} objets), {} retirés en {} ms",
                    scanId, r.trigger(), full ? " (réécriture complète)" : "", written, itemRows, stored.size(),
                    System.currentTimeMillis() - start);
        } else {
            LOG.debug("Scan {} ({}) : aucune modification", scanId, r.trigger());
        }
        if (scanId > HISTORY) {
            runs.deleteUnchangedUpTo(scanId - HISTORY);
        }
    }

    /** Détail d'un scan, une ligne par fichier, limité à la taille de la colonne. */
    private static final class Details {
        private static final int MAX = 3900;
        private final StringBuilder text = new StringBuilder();
        private boolean truncated;

        void add(String status, String ownerId, String message) {
            if (truncated) {
                return;
            }
            String line = status + "\t" + ownerId
                    + (message == null ? "" : "\t" + message.replace('\n', ' ').replace('\t', ' '));
            if (text.length() + line.length() + 1 > MAX) {
                text.append(text.isEmpty() ? "" : "\n").append('…');
                truncated = true;
                return;
            }
            text.append(text.isEmpty() ? "" : "\n").append(line);
        }

        String text() {
            return text.isEmpty() ? null : text.toString();
        }
    }

    /** Retire de la base tout ce qui vient d'un fichier. */
    private void deleteOwner(String ownerId) {
        em.createQuery("delete from ItemStatEntity s where s.ownerId = :id").setParameter("id", ownerId).executeUpdate();
        em.createQuery("delete from ItemEntity i where i.ownerId = :id").setParameter("id", ownerId).executeUpdate();
        em.createQuery("delete from StashTabEntity t where t.stashId = :id").setParameter("id", ownerId).executeUpdate();
        em.createQuery("delete from CharacterEntity c where c.id = :id").setParameter("id", ownerId).executeUpdate();
        em.createQuery("delete from StashEntity s where s.id = :id").setParameter("id", ownerId).executeUpdate();
        em.createQuery("delete from SaveFileEntity f where f.ownerId = :id").setParameter("id", ownerId).executeUpdate();
    }

    /** Écrit tout ce qui a été lu dans un fichier ; renvoie le nombre d'objets écrits (objets sertis compris). */
    private int insertOwner(OwnerSource source, Language lang, Language itemLang, long scanId) {
        persist(SaveFileEntity.of(source, scanId));
        if (source.character() != null) {
            persist(CharacterEntity.of(source.character(), source.parsed(), source.items().size(), scanId));
        }
        if (source.stash() != null) {
            persist(StashEntity.of(source.stash(), source.items().size(), scanId));
            if (source.parsed() instanceof List<?> tabs) {
                int number = 0;
                for (Object o : tabs) {
                    D2iParser.StashTab tab = (D2iParser.StashTab) o;
                    Integer n = tab.type() == D2iParser.TAB_NORMAL ? ++number : null;
                    persist(StashTabEntity.of(source.ownerId(), tab, n, scanId));
                }
            }
        }
        String socketedLabel = lang == Language.FR ? "Serti" : "Socketed";
        int count = 0;
        for (OwnerSource.SourceItem item : source.items()) {
            count += insertItem(item.record(), item.raw(), item.listed(), null, null, source.level(), itemLang,
                    socketedLabel, scanId);
        }
        return count;
    }

    /** Écrit un objet, ses stats brutes et, à la suite, les objets sertis dans ses châsses. */
    private int insertItem(ItemRecord r, ParsedItem raw, boolean listed, String parentId, Integer socketIndex,
                           int level, Language itemLang, String socketedLabel, long scanId) {
        persist(ItemEntity.of(r, raw, listed, parentId, socketIndex, json.writeValueAsString(r.item()), scanId));
        int rank = 0;
        rank = insertStats(r, raw.stats, "item", rank, scanId);
        for (int i = 0; i < raw.setBonusStats.size(); i++) {
            rank = insertStats(r, raw.setBonusStats.get(i), "set" + (i + 1), rank, scanId);
        }
        insertStats(r, raw.runewordStats, "runeword", rank, scanId);
        int count = 1;
        for (int i = 0; i < raw.socketed.size(); i++) {
            ParsedItem child = raw.socketed.get(i);
            DescribedItem d = describer.describe(child, itemLang, Math.max(1, level));
            ItemRecord childRecord = new ItemRecord(r.id() + "/s" + i, d, r.ownerType(), r.ownerId(), r.ownerName(),
                    r.ownerClass(), r.folder(), r.archived(), "socketed", socketedLabel, i, 0);
            count += insertItem(childRecord, child, false, r.id(), i, level, itemLang, socketedLabel, scanId);
        }
        return count;
    }

    private int insertStats(ItemRecord r, List<Stat> stats, String list, int rank, long scanId) {
        for (Stat s : stats) {
            GameData.StatDef def = data.statOrNull(s.id());
            persist(ItemStatEntity.of(r.id(), rank++, r.ownerId(), list, s.id(), def == null ? null : def.name(),
                    s.layer(), s.value(), scanId));
        }
        return rank;
    }

    private void persist(Object entity) {
        em.persist(entity);
        if (++pending % BATCH == 0) {
            em.flush();
            em.clear();
        }
    }

    /**
     * Version des données en base : {@code FORMAT} et version de l'application (celle du pom, lue dans le jar). Une
     * réécriture complète n'a lieu qu'à une nouvelle version ou un nouveau {@code FORMAT}, jamais à une simple
     * recompilation (les classes compilées par Maven et par l'éditeur diffèrent, leur date aussi).
     *
     * @param pomProperties {@code pom.properties} du jar (null hors du jar : version « dev »)
     */
    static String buildStamp(InputStream pomProperties) {
        String version = "dev";
        try (InputStream in = pomProperties) {
            if (in != null) {
                Properties props = new Properties();
                props.load(in);
                version = props.getProperty("version", version);
            }
        } catch (IOException e) {
            // version inconnue : « dev »
        }
        return FORMAT + "-" + version;
    }

    /** Une page de l'historique des scans, du plus récent au plus ancien. */
    @Transactional(readOnly = true)
    public Page<ScanRun> history(int page, int size) {
        return runs.findAll(PageRequest.of(page, size, Sort.by(Sort.Direction.DESC, "id")));
    }
}
