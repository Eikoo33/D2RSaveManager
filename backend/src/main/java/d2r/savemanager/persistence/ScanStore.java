package d2r.savemanager.persistence;

import java.time.Instant;
import java.util.List;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.library.ScanListener;
import d2r.savemanager.library.ScanResult;
import jakarta.persistence.EntityManager;
import jakarta.persistence.PersistenceContext;
import tools.jackson.databind.json.JsonMapper;

/**
 * Enregistre chaque scan en base. Les personnages, coffres et objets ne sont réécrits que si les sauvegardes
 * (ou le dossier, ou la langue) ont changé depuis le dernier enregistrement ; chaque scan est historisé.
 */
@Service
public class ScanStore implements ScanListener {

    private static final Logger LOG = LoggerFactory.getLogger(ScanStore.class);
    private static final int BATCH = 500;
    private static final int HISTORY = 2000;

    @PersistenceContext
    private EntityManager em;

    private final ScanRunRepository runs;
    private final JsonMapper json = JsonMapper.builder().build();

    public ScanStore(ScanRunRepository runs) {
        this.runs = runs;
    }

    @Override
    @Transactional
    public void onScan(ScanResult r) {
        String root = r.root().toString();
        String lang = r.language().name().toLowerCase();
        boolean changed = runs.findTopByChangedTrueOrderByIdDesc()
                .map(last -> !r.fingerprint().equals(last.getFingerprint()) || !root.equals(last.getSavesDir())
                        || !lang.equals(last.getLanguage()))
                .orElse(true);
        int errors = (int) (r.characters().stream().filter(c -> c.error() != null).count()
                + r.stashes().stream().filter(s -> s.error() != null).count());
        ScanRun run = new ScanRun(Instant.ofEpochMilli(r.startedAt()), r.durationMs(), r.trigger(), root, lang,
                r.fingerprint(), changed, r.characters().size(), r.stashes().size(), r.items().size(), errors);
        em.persist(run);
        em.flush();
        long scanId = run.getId();

        if (changed) {
            long start = System.currentTimeMillis();
            em.createQuery("delete from ItemEntity").executeUpdate();
            em.createQuery("delete from CharacterEntity").executeUpdate();
            em.createQuery("delete from StashEntity").executeUpdate();
            int n = 0;
            for (CharacterInfo c : r.characters()) {
                em.persist(CharacterEntity.of(c, scanId));
                n = flushEvery(++n);
            }
            for (StashInfo s : r.stashes()) {
                em.persist(StashEntity.of(s, scanId));
                n = flushEvery(++n);
            }
            List<ItemRecord> items = r.items();
            for (ItemRecord item : items) {
                em.persist(ItemEntity.of(item, json.writeValueAsString(item.item()), scanId));
                n = flushEvery(++n);
            }
            em.flush();
            em.clear();
            LOG.info("Scan {} ({}) enregistré en base : {} personnages, {} coffres, {} objets en {} ms", scanId,
                    r.trigger(), r.characters().size(), r.stashes().size(), items.size(),
                    System.currentTimeMillis() - start);
        } else {
            LOG.debug("Scan {} ({}) : aucune modification", scanId, r.trigger());
        }
        if (scanId > HISTORY) {
            runs.deleteUnchangedUpTo(scanId - HISTORY);
        }
    }

    private int flushEvery(int n) {
        if (n % BATCH == 0) {
            em.flush();
            em.clear();
        }
        return n;
    }

    @Transactional(readOnly = true)
    public List<ScanRun> history() {
        return runs.findTop50ByOrderByIdDesc();
    }
}
