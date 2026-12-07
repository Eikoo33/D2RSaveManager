package d2r.savemanager.library;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.BasicFileAttributes;
import java.text.Normalizer;
import java.time.Instant;
import java.time.ZoneId;
import java.time.format.DateTimeFormatter;
import java.util.ArrayList;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;
import java.util.function.Function;
import java.util.function.Predicate;
import java.util.stream.Stream;

import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Service;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.describe.DescribedItem;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.Models.CharacterDetail;
import d2r.savemanager.library.Models.OccupiedCells;
import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.Facet;
import d2r.savemanager.library.Models.FolderInfo;
import d2r.savemanager.library.Models.ItemGroup;
import d2r.savemanager.library.Models.ItemPage;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.Models.SetInfo;
import d2r.savemanager.library.Models.SetMember;
import d2r.savemanager.library.Models.SetOwner;
import d2r.savemanager.library.Models.UniqueInfo;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.parser.ParsedCharacter;
import d2r.savemanager.parser.ParsedItem;

/**
 * Inventaire des sauvegardes : personnages actifs (racine), archives (sous-dossiers),
 * coffres partagés et index de tous les objets. Les fichiers ne sont relus que s'ils ont changé.
 */
@Service
public class SaveLibrary {

    private static final Logger LOG = LoggerFactory.getLogger(SaveLibrary.class);

    private static final String[] CLASS_KEYS = {
            "Amazon", "Sorceress", "Necromancer", "Paladin", "Barbarian", "Druid", "Assassin", "Warlock"};

    private static final String[][] BODY_LOCATIONS = {
            {"", ""}, {"Tête", "Head"}, {"Cou", "Neck"}, {"Torse", "Torso"}, {"Main droite", "Right hand"},
            {"Main gauche", "Left hand"}, {"Anneau droit", "Right ring"}, {"Anneau gauche", "Left ring"},
            {"Ceinture", "Belt"}, {"Pieds", "Feet"}, {"Mains", "Gloves"},
            {"Main droite (arme secondaire)", "Right hand (swap)"}, {"Main gauche (arme secondaire)", "Left hand (swap)"}};

    private record IndexedItem(ItemRecord record, String searchText) {
    }

    private record Snapshot(long scannedAt, long fingerprint, Path root, Language language, Language itemLanguage,
                            boolean rootExists,
                            List<FolderInfo> folders, List<CharacterInfo> characters, List<StashInfo> stashes,
                            Map<String, List<ItemRecord>> itemsByOwner, Map<String, List<OccupiedCells>> hiddenByOwner,
                            List<IndexedItem> items, List<OwnerSource> sources) {
    }

    private final AppSettings settings;
    private final GameData data;
    private final D2sParser d2sParser;
    private final D2iParser d2iParser;
    private final ItemDescriber describer;
    /** fichiers analysés, conservés sur disque entre deux lancements */
    private final ParseCache cache;
    /** date, taille et type des fichiers lus pendant le scan en cours : un seul accès disque par fichier */
    private final Map<Path, BasicFileAttributes> scanStats = new HashMap<>();
    /** tout ce que le scan en cours a lu, fichier par fichier, pour la base */
    private List<OwnerSource> scanSources = new ArrayList<>();
    private final List<ScanListener> listeners;
    private volatile Snapshot snapshot;
    private volatile String lastTrigger;

    public SaveLibrary(AppSettings settings, GameData data, D2sParser d2sParser, D2iParser d2iParser,
                       ItemDescriber describer, List<ScanListener> listeners) {
        this.settings = settings;
        this.data = data;
        this.d2sParser = d2sParser;
        this.d2iParser = d2iParser;
        this.describer = describer;
        this.listeners = listeners;
        this.cache = new ParseCache(settings.dataDir().resolve("parse-cache.bin"));
    }

    // ------------------------------------------------------------------ instantané

    /**
     * Instantané courant. Il n'est recalculé qu'à la demande : scan planifié, bouton « relire », ou après une
     * modification (déplacement, réglages) qui l'a invalidé.
     */
    private Snapshot current() {
        Snapshot s = snapshot;
        if (isFresh(s)) {
            return s;
        }
        synchronized (this) {
            s = snapshot;
            return isFresh(s) ? s : refreshLocked(lastTrigger == null ? ScanResult.STARTUP : ScanResult.CHANGE);
        }
    }

    private boolean isFresh(Snapshot s) {
        return s != null && s.root().equals(settings.savesDir()) && s.language() == settings.language()
                && s.itemLanguage() == settings.itemLanguage();
    }

    /** Force une relecture au prochain accès. */
    public void invalidate() {
        snapshot = null;
    }

    /** Relit immédiatement les sauvegardes et transmet le résultat aux écouteurs (base de données…). */
    public synchronized void refresh(String trigger) {
        refreshLocked(trigger);
    }

    private Snapshot refreshLocked(String trigger) {
        long start = System.currentTimeMillis();
        Snapshot s = scan(settings.savesDir(), settings.language(), settings.itemLanguage());
        snapshot = s;
        lastTrigger = trigger;
        int[] stats = cache.takeStats();
        LOG.info("Scan ({}) : {} personnages, {} objets en {} ms ({} fichiers relus, {} repris du cache)", trigger,
                s.characters().size(), s.items().size(), s.scannedAt() - start, stats[1], stats[0]);
        ScanResult result = new ScanResult(trigger, start, s.scannedAt() - start, s.root(), s.language(),
                s.rootExists(), Long.toHexString(s.fingerprint()), s.characters(), s.stashes(),
                s.items().stream().map(IndexedItem::record).toList(), s.itemLanguage(), s.sources(), stats[1],
                stats[0]);
        for (ScanListener listener : listeners) {
            try {
                listener.onScan(result);
            } catch (RuntimeException e) {
                LOG.error("Enregistrement du scan impossible ({}) : {}", listener.getClass().getSimpleName(),
                        e.getMessage(), e);
            }
        }
        return s;
    }

    /** Déclencheur du dernier scan (STARTUP, SCHEDULED, MANUAL, CHANGE). */
    public String lastTrigger() {
        return lastTrigger;
    }

    public long scannedAt() {
        return current().scannedAt();
    }

    /**
     * Relit les sauvegardes seulement si l'une d'elles a changé depuis le dernier scan (ajout, modification,
     * déplacement, suppression). La vérification ne lit que la liste des fichiers et la date et la taille des
     * {@code .d2s} / {@code .d2i} : elle peut tourner toutes les deux secondes.
     *
     * @return vrai si un scan a eu lieu
     */
    public synchronized boolean refreshIfChanged(String trigger) {
        Snapshot s = snapshot;
        if (s == null || !isFresh(s)) {
            refreshLocked(trigger);
            return true;
        }
        long fp = quickFingerprint(s.root(), s.language(), s.itemLanguage());
        if (fp == s.fingerprint()) {
            return false;
        }
        refreshLocked(trigger);
        return true;
    }

    /** Même empreinte que {@link #scan}, calculée sans analyser les fichiers. */
    private static long quickFingerprint(Path root, Language lang, Language itemLang) {
        if (!Files.isDirectory(root)) {
            return 0;
        }
        List<Path> dirs = new ArrayList<>();
        dirs.add(root);
        try (Stream<Path> sub = Files.list(root)) {
            sub.filter(SaveFiles::isArchiveFolder)
                    .sorted(Comparator.comparing(p -> p.getFileName().toString().toLowerCase(Locale.ROOT)))
                    .forEach(dirs::add);
        } catch (IOException e) {
            return -1;
        }
        long fingerprint = (root.hashCode() * 31L + lang.ordinal()) * 31L + itemLang.ordinal();
        for (Path dir : dirs) {
            List<Path> files;
            try (Stream<Path> list = Files.list(dir)) {
                files = list.sorted().toList();
            } catch (IOException e) {
                continue;
            }
            for (Path file : files) {
                String ext = SaveFiles.extension(file).toLowerCase(Locale.ROOT);
                if (!ext.equals("d2s") && !ext.equals("d2i")) {
                    continue;
                }
                try {
                    BasicFileAttributes attrs = Files.readAttributes(file, BasicFileAttributes.class);
                    if (attrs.isRegularFile()) {
                        fingerprint = fingerprint * 31 + file.hashCode() * 31L + attrs.lastModifiedTime().toMillis() * 17
                                + attrs.size();
                    }
                } catch (IOException ignored) {
                    // fichier disparu entre la liste et la lecture : il ne compte pas, comme dans scan()
                }
            }
        }
        return fingerprint;
    }

    /** Empreinte du contenu : ne change que si des sauvegardes ont été ajoutées, modifiées ou déplacées. */
    public long fingerprint() {
        return current().fingerprint();
    }

    /** {@code lang} : langue de l'interface (emplacements, onglets, classes) ; {@code itemLang} : texte des objets */
    private Snapshot scan(Path root, Language lang, Language itemLang) {
        long start = System.currentTimeMillis();
        List<FolderInfo> folders = new ArrayList<>();
        List<CharacterInfo> characters = new ArrayList<>();
        List<StashInfo> stashes = new ArrayList<>();
        Map<String, List<ItemRecord>> byOwner = new LinkedHashMap<>();
        Map<String, List<OccupiedCells>> hidden = new LinkedHashMap<>();
        List<IndexedItem> items = new ArrayList<>();
        boolean exists = Files.isDirectory(root);
        if (!exists) {
            return new Snapshot(start, 0, root, lang, itemLang, false, folders, characters, stashes, byOwner, hidden, items,
                    List.of());
        }

        List<Path> dirs = new ArrayList<>();
        dirs.add(root);
        try (Stream<Path> sub = Files.list(root)) {
            sub.filter(SaveFiles::isArchiveFolder)
                    .sorted(Comparator.comparing(p -> p.getFileName().toString().toLowerCase(Locale.ROOT)))
                    .forEach(dirs::add);
        } catch (IOException e) {
            LOG.warn("Lecture impossible de {} : {}", root, e.getMessage());
        }

        scanStats.clear();
        scanSources = new ArrayList<>();
        cache.beginScan();
        long fingerprint = (root.hashCode() * 31L + lang.ordinal()) * 31L + itemLang.ordinal();
        for (Path dir : dirs) {
            String folder = dir.equals(root) ? "" : dir.getFileName().toString();
            List<Path> files;
            try (Stream<Path> list = Files.list(dir)) {
                // noms seulement : seuls les .d2s et .d2i sont ensuite examinés sur disque
                files = list.sorted().toList();
            } catch (IOException e) {
                LOG.warn("Lecture impossible de {} : {}", dir, e.getMessage());
                continue;
            }
            int count = 0;
            for (Path file : files) {
                String ext = SaveFiles.extension(file).toLowerCase(Locale.ROOT);
                if (!ext.equals("d2s") && !ext.equals("d2i")) {
                    continue;
                }
                BasicFileAttributes attrs = stat(file);
                if (attrs == null || !attrs.isRegularFile()) {
                    continue;
                }
                fingerprint = fingerprint * 31 + file.hashCode() * 31L + attrs.lastModifiedTime().toMillis() * 17
                        + attrs.size();
                if (ext.equals("d2s")) {
                    count++;
                    scanCharacter(file, folder, files, lang, itemLang, characters, byOwner, hidden, items);
                } else if (ext.equals("d2i")) {
                    scanStash(file, folder, lang, itemLang, stashes, byOwner, items);
                }
            }
            folders.add(new FolderInfo(folder, folder.isEmpty()
                    ? (lang == Language.FR ? "Personnages actifs" : "Active characters") : folder,
                    folder.isEmpty(), count));
        }
        cache.endScan();
        cache.save();
        scanStats.clear();
        long end = System.currentTimeMillis();
        LOG.debug("Analyse de {} en {} ms : {} personnages, {} objets", root, end - start, characters.size(),
                items.size());
        List<OwnerSource> sources = scanSources;
        scanSources = new ArrayList<>();
        return new Snapshot(end, fingerprint, root, lang, itemLang, true, folders, characters, stashes, byOwner, hidden, items,
                sources);
    }

    /** attributs du fichier, lus une seule fois par scan ; null s'il est illisible */
    private BasicFileAttributes stat(Path file) {
        return scanStats.computeIfAbsent(file, f -> {
            try {
                return Files.readAttributes(f, BasicFileAttributes.class);
            } catch (IOException e) {
                return null;
            }
        });
    }

    private long modifiedOf(Path file) {
        BasicFileAttributes a = stat(file);
        return a == null ? 0 : a.lastModifiedTime().toMillis();
    }

    private Object cached(Path file, Function<byte[], Object> parser) {
        try {
            BasicFileAttributes attrs = stat(file);
            if (attrs == null) {
                throw new IOException("Fichier illisible : " + file);
            }
            long modified = attrs.lastModifiedTime().toMillis();
            long size = attrs.size();
            Object hit = cache.get(file, modified, size);
            if (hit != null) {
                return hit;
            }
            // pourquoi relire : sauvegarde modifiée (déjà connue), nouvelle sauvegarde, ou cache vide (premier lancement)
            boolean modifiedFile = cache.known(file);
            boolean coldCache = !modifiedFile && cache.isColdScan();
            long t0 = System.nanoTime();
            Object value;
            try {
                value = parser.apply(Files.readAllBytes(file));
            } catch (RuntimeException e) {
                value = e;
            }
            cache.put(file, modified, size, value);
            logReload(file, modified, modifiedFile, coldCache, value, (System.nanoTime() - t0) / 1_000_000);
            return value;
        } catch (IOException e) {
            return e;
        }
    }

    private static final DateTimeFormatter LOG_TIME = DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm:ss")
            .withZone(ZoneId.systemDefault());

    /**
     * Journal d'une sauvegarde relue : INFO pour une sauvegarde modifiée ou nouvelle, DEBUG pendant un premier
     * lancement (cache vide), où toutes les sauvegardes sont relues.
     */
    private void logReload(Path file, long modified, boolean modifiedFile, boolean coldCache, Object value, long ms) {
        Path parent = file.getParent();
        String folder = parent == null || parent.equals(settings.savesDir()) ? "" : parent.getFileName() + "/";
        boolean stash = SaveFiles.extension(file).equalsIgnoreCase("d2i");
        String what = (stash ? "Coffre partagé " : "Personnage ") + folder
                + (stash ? file.getFileName() : SaveFiles.baseName(file));
        String why = modifiedFile ? "modifié le " + LOG_TIME.format(Instant.ofEpochMilli(modified)) : "nouveau";
        if (value instanceof Throwable t) {
            LOG.warn("{} relu ({}) en {} ms : illisible ({})", what, why, ms, t.getMessage());
        } else if (coldCache) {
            LOG.debug("{} lu en {} ms (cache vide)", what, ms);
        } else {
            LOG.info("{} relu ({}) en {} ms", what, why, ms);
        }
    }

    private void scanCharacter(Path file, String folder, List<Path> folderFiles, Language lang, Language itemLang,
                               List<CharacterInfo> characters, Map<String, List<ItemRecord>> byOwner,
                               Map<String, List<OccupiedCells>> hidden, List<IndexedItem> index) {
        String name = SaveFiles.baseName(file);
        String id = folder + "/" + name;
        List<String> files = folderFiles.stream()
                .filter(p -> SaveFiles.baseName(p).equalsIgnoreCase(name))
                .map(p -> p.getFileName().toString())
                .filter(n -> n.contains(".") && !n.toLowerCase(Locale.ROOT).endsWith(".fltr"))
                .toList();
        long modified = modifiedOf(file);
        Object parsed = cached(file, d2sParser::parse);
        String signature = String.valueOf(files.hashCode());
        if (!(parsed instanceof ParsedCharacter c)) {
            String error = parsed instanceof Exception e ? e.getMessage() : "Fichier illisible";
            CharacterInfo info = new CharacterInfo(id, name, folder, !folder.isEmpty(), -1, "?", 0, false, false,
                    false, false, 0, "", 0, modified, 0, 0, 0, files, error, false);
            characters.add(info);
            addSource("character", id, file, signature, 1, info, null, parsed, List.of(), List.of(), Set.of());
            return;
        }
        String className = c.classId >= 0 && c.classId < CLASS_KEYS.length
                ? data.strings().get(CLASS_KEYS[c.classId], lang) : "?";
        List<ItemRecord> records = new ArrayList<>();
        List<ParsedItem> raws = new ArrayList<>();
        int counter = 0;
        for (ParsedItem item : c.items) {
            records.add(record(id + "#" + counter++, item, "character", id, name, className, folder, c.level,
                    characterLocation(item, lang), itemLang));
            raws.add(item);
        }
        for (ParsedItem item : c.mercItems) {
            records.add(record(id + "#" + counter++, item, "character", id, name, className, folder, c.level,
                    new String[] {"mercenary", lang == Language.FR ? "Mercenaire" : "Mercenary"}, itemLang));
            raws.add(item);
        }
        for (ParsedItem item : c.corpseItems) {
            records.add(record(id + "#" + counter++, item, "character", id, name, className, folder, c.level,
                    new String[] {"corpse", lang == Language.FR ? "Cadavre" : "Corpse"}, itemLang));
            raws.add(item);
        }
        for (ParsedItem item : c.golemItems) {
            records.add(record(id + "#" + counter++, item, "character", id, name, className, folder, c.level,
                    new String[] {"golem", lang == Language.FR ? "Golem de fer" : "Iron golem"}, itemLang));
            raws.add(item);
        }
        hidden.put(id, hiddenCells(records));
        List<ItemRecord> all = List.copyOf(records);
        addRecords(id, records, byOwner, index);
        CharacterInfo info = new CharacterInfo(id, name, folder, !folder.isEmpty(), c.classId, className, c.level,
                c.hardcore, c.dead, c.ladder, c.expansion, c.gameVersion, gameVersionLabel(c.gameVersion, lang),
                c.version, modified, c.gold, c.stashGold, records.size(), files, c.itemError, c.hasMercenary);
        characters.add(info);
        addSource("character", id, file, signature, c.level, info, null, c, all, raws, Set.of());
    }

    private void scanStash(Path file, String folder, Language lang, Language itemLang, List<StashInfo> stashes,
                           Map<String, List<ItemRecord>> byOwner, List<IndexedItem> index) {
        String fileName = file.getFileName().toString();
        String id = folder + "/" + fileName;
        String name = stashName(fileName, lang);
        long modified = modifiedOf(file);
        Object parsed = cached(file, d2iParser::parse);
        if (!(parsed instanceof List<?> tabs)) {
            String error = parsed instanceof Exception e ? e.getMessage() : "Fichier illisible";
            StashInfo info = new StashInfo(id, name, folder, !folder.isEmpty(), fileName, modified, 0, 0, error, 0,
                    false, 0, 0, 0, 0, 0, 0, 0);
            stashes.add(info);
            addSource("stash", id, file, "", 99, null, info, parsed, List.of(), List.of(), Set.of());
            return;
        }
        List<ItemRecord> records = new ArrayList<>();
        List<ParsedItem> raws = new ArrayList<>();
        /** piles vides de l'onglet matériaux : enregistrées en base, mais pas listées */
        Set<ItemRecord> empty = new HashSet<>();
        String error = null;
        int counter = 0;
        int normalTabs = 0;
        boolean materials = false;
        long gold = 0;
        for (Object o : tabs) {
            D2iParser.StashTab tab = (D2iParser.StashTab) o;
            gold += tab.gold();
            if (tab.type() == D2iParser.TAB_MATERIALS) {
                materials = true;
                counter = addMaterials(records, raws, empty, tab, id, name, folder, lang, itemLang, counter);
                if (tab.error() != null) {
                    error = tab.error();
                }
                continue;
            }
            if (tab.type() != D2iParser.TAB_NORMAL) {
                continue; // chronique : pas d'objets
            }
            // numérotation des seuls onglets normaux, comme dans le jeu
            int number = ++normalTabs;
            String tabLabel = (lang == Language.FR ? "Onglet " : "Tab ") + number;
            for (ParsedItem item : tab.items()) {
                records.add(record(id + "#" + counter++, item, "stash", id, name, null, folder, 99,
                        new String[] {"stash-tab-" + number, tabLabel}, itemLang));
                raws.add(item);
            }
            if (tab.error() != null) {
                error = tab.error();
            }
        }
        List<ItemRecord> all = List.copyOf(records);
        records.removeIf(empty::contains);
        addRecords(id, records, byOwner, index);
        StashInfo info = new StashInfo(id, name, folder, !folder.isEmpty(), fileName, modified,
                normalTabs + (materials ? 3 : 0), records.size(), error, normalTabs, materials, gold,
                count(records, r -> "rune".equals(r.item().category())),
                count(records, r -> "gem".equals(r.item().category())),
                count(records, r -> "stash-materials".equals(r.location())),
                count(records, r -> "unique".equals(r.item().quality())),
                count(records, r -> "set".equals(r.item().quality())),
                count(records, r -> r.item().runeword()));
        stashes.add(info);
        addSource("stash", id, file, "", 99, null, info, parsed, all, raws, empty);
    }

    /** emplacements des piles de l'onglet matériaux, dont la quantité est la taille de pile */
    private static final Set<String> MATERIALS_LOCATIONS = Set.of("stash-runes", "stash-gems", "stash-materials");

    /**
     * Nombre d'objets retenus par {@code filter} : une pile de l'onglet matériaux compte sa quantité, un objet d'un
     * onglet normal compte un. Les piles vides ont déjà été retirées de {@code records}.
     */
    private static int count(List<ItemRecord> records, Predicate<ItemRecord> filter) {
        int count = 0;
        for (ItemRecord r : records) {
            if (filter.test(r)) {
                count += MATERIALS_LOCATIONS.contains(r.location()) ? r.item().quantity() : 1;
            }
        }
        return count;
    }

    /**
     * Garde pour la base tout ce qui a été lu dans un fichier. {@code records} et {@code raws} vont de pair (même
     * ordre) ; un objet masqué (potion) ou une pile vide ({@code empty}) est enregistré mais marqué non listé.
     */
    private void addSource(String ownerType, String id, Path file, String extraSignature, int level,
                           CharacterInfo character, StashInfo stash, Object parsed, List<ItemRecord> records,
                           List<ParsedItem> raws, Set<ItemRecord> empty) {
        BasicFileAttributes a = stat(file);
        long modified = a == null ? 0 : a.lastModifiedTime().toMillis();
        long size = a == null ? -1 : a.size();
        List<OwnerSource.SourceItem> items = new ArrayList<>(records.size());
        for (int i = 0; i < records.size(); i++) {
            ItemRecord r = records.get(i);
            boolean listed = !HIDDEN_CATEGORIES.contains(r.item().category()) && !empty.contains(r);
            items.add(new OwnerSource.SourceItem(r, raws.get(i), listed));
        }
        String signature = modified + ":" + size + (extraSignature.isEmpty() ? "" : ":" + extraSignature);
        scanSources.add(new OwnerSource(ownerType, id, file.toString(), modified, size, signature, level, character,
                stash, parsed instanceof Throwable t ? t.getMessage() : parsed, items));
    }

    /**
     * Onglet matériaux (Reign of the Warlock) : une pile par type d'objet, répartie en trois onglets
     * Runes / Gemmes / Matériaux. La quantité est la taille de pile ; une pile vide (0) n'est pas un objet possédé.
     */
    private int addMaterials(List<ItemRecord> records, List<ParsedItem> raws, Set<ItemRecord> empty,
                             D2iParser.StashTab tab, String id, String name, String folder,
                             Language lang, Language itemLang, int counter) {
        boolean fr = lang == Language.FR;
        for (ParsedItem item : tab.items()) {
            int quantity = item.stackSize != null ? item.stackSize : item.quantity != null ? item.quantity : 1;
            ItemRecord r = record(id + "#" + counter++, item, "stash", id, name, null, folder, 99,
                    new String[] {"", ""}, itemLang);
            String[] location = switch (r.item().category()) {
                case "rune" -> new String[] {"stash-runes", "Runes"};
                case "gem" -> new String[] {"stash-gems", fr ? "Gemmes" : "Gems"};
                default -> new String[] {"stash-materials", fr ? "Matériaux" : "Materials"};
            };
            ItemRecord stack = new ItemRecord(r.id(), r.item().withQuantity(Math.max(0, quantity)), r.ownerType(),
                    r.ownerId(), r.ownerName(), r.ownerClass(), r.folder(), r.archived(), location[0], location[1], 0, 0);
            records.add(stack);
            raws.add(item);
            if (quantity <= 0) {
                empty.add(stack); // pile vide : pas un objet possédé
            }
        }
        return counter;
    }

    /** catégories jamais listées : ni dans le détail, ni dans les coffres, ni dans la recherche, ni dans les compteurs */
    private static final Set<String> HIDDEN_CATEGORIES = Set.of("poti");

    /** cases des grilles (inventaire, coffre, cube) prises par des objets masqués (potions) */
    private static List<OccupiedCells> hiddenCells(List<ItemRecord> records) {
        List<OccupiedCells> cells = new ArrayList<>();
        for (ItemRecord r : records) {
            String loc = r.location();
            if (HIDDEN_CATEGORIES.contains(r.item().category())
                    && ("inventory".equals(loc) || "stash".equals(loc) || "cube".equals(loc))) {
                Integer w = r.item().invWidth();
                Integer h = r.item().invHeight();
                cells.add(new OccupiedCells(loc, r.x(), r.y(), w == null ? 1 : w, h == null ? 1 : h));
            }
        }
        return cells;
    }

    /** Indexe les objets d'un propriétaire ; retire de la liste (modifiée en place) les catégories masquées. */
    private void addRecords(String ownerId, List<ItemRecord> records, Map<String, List<ItemRecord>> byOwner,
                            List<IndexedItem> index) {
        records.removeIf(r -> HIDDEN_CATEGORIES.contains(r.item().category()));
        byOwner.put(ownerId, records);
        for (ItemRecord r : records) {
            index.add(new IndexedItem(r, searchText(r)));
        }
    }

    private ItemRecord record(String id, ParsedItem item, String ownerType, String ownerId, String ownerName,
                              String ownerClass, String folder, int level, String[] location, Language itemLang) {
        DescribedItem d = describer.describe(item, itemLang, Math.max(1, level));
        // objet équipé : x porte le numéro d'emplacement (1 = tête … 12 = main gauche de l'arme secondaire)
        boolean equipped = item.mode == 1;
        return new ItemRecord(id, d, ownerType, ownerId, ownerName, ownerClass, folder, !folder.isEmpty(),
                location[0], location[1], equipped ? item.bodyLocation : item.x, equipped ? 0 : item.y);
    }

    private static String[] characterLocation(ParsedItem item, Language lang) {
        boolean fr = lang == Language.FR;
        switch (item.mode) {
            case 1 -> {
                int loc = item.bodyLocation;
                String label = loc > 0 && loc < BODY_LOCATIONS.length ? BODY_LOCATIONS[loc][fr ? 0 : 1] : "?";
                return new String[] {"equipped", (fr ? "Équipé — " : "Equipped — ") + label};
            }
            case 2 -> {
                return new String[] {"belt", fr ? "Ceinture (potions)" : "Belt"};
            }
            case 4 -> {
                return new String[] {"cursor", fr ? "Curseur" : "Cursor"};
            }
            default -> {
                return switch (item.storePage) {
                    case 0 -> new String[] {"inventory", fr ? "Inventaire" : "Inventory"};
                    case 3 -> new String[] {"cube", fr ? "Cube horadrique" : "Horadric Cube"};
                    case 4 -> new String[] {"stash", fr ? "Coffre personnel" : "Personal stash"};
                    default -> new String[] {"other", fr ? "Autre" : "Other"};
                };
            }
        }
    }

    private static String gameVersionLabel(int version, Language lang) {
        return switch (version) {
            case 1 -> lang == Language.FR ? "Classique" : "Classic";
            case 2 -> "Lord of Destruction";
            case 3 -> "Reign of the Warlock";
            default -> "";
        };
    }

    private static String stashName(String fileName, Language lang) {
        String lower = fileName.toLowerCase(Locale.ROOT);
        boolean fr = lang == Language.FR;
        String mode = lower.contains("hardcore") ? "HC" : "SC";
        String base = (fr ? "Coffre partagé " : "Shared stash ") + mode;
        if (!lower.startsWith("modern")) {
            base += fr ? " (ancien format)" : " (legacy)";
        }
        return base;
    }

    // ------------------------------------------------------------------ requêtes

    public boolean rootExists() {
        return current().rootExists();
    }

    public List<FolderInfo> folders() {
        return current().folders();
    }

    public List<CharacterInfo> characters() {
        return current().characters();
    }

    public List<StashInfo> stashes() {
        return current().stashes();
    }

    public int itemCount() {
        return current().items().size();
    }

    public CharacterDetail character(String folder, String name) {
        Snapshot s = current();
        String id = (folder == null ? "" : folder) + "/" + name;
        CharacterInfo info = s.characters().stream()
                .filter(c -> c.id().equalsIgnoreCase(id))
                .findFirst()
                .orElseThrow(() -> new NotFoundException(Language.tr("Character not found: ", "Personnage introuvable : ") + name));
        return new CharacterDetail(info, s.itemsByOwner().getOrDefault(info.id(), List.of()),
                s.hiddenByOwner().getOrDefault(info.id(), List.of()));
    }

    public List<ItemRecord> ownerItems(String ownerId) {
        return current().itemsByOwner().getOrDefault(ownerId, List.of());
    }

    /**
     * {@code code} : code(s) de la base, séparés par des virgules (ex. {@code cm3,cs2} pour les charmes géants),
     * à l'intérieur de la catégorie choisie
     */
    public record ItemQuery(String q, String category, String code, String quality, String scope, String owner,
                            Boolean ethereal, Integer minSockets, String sort, int page, int size) {
    }

    /** Exemplaires d'un objet unique (uniqueitems.txt) et leurs propriétaires, actifs et archivés. */
    public UniqueInfo uniqueInfo(int uniqueId) {
        Snapshot s = current();
        List<ItemRecord> copies = new ArrayList<>();
        for (IndexedItem it : s.items()) {
            if (Integer.valueOf(uniqueId).equals(it.record().item().uniqueId())) {
                copies.add(it.record());
            }
        }
        if (copies.isEmpty()) {
            throw new NotFoundException(Language.tr("Unique item not found: ", "Objet unique introuvable : ")
                    + uniqueId);
        }
        DescribedItem first = copies.get(0).item();
        return new UniqueInfo(uniqueId, first.name(), first.baseName(), owners(copies));
    }

    /** Propriétaires d'exemplaires : personnages actifs d'abord, puis par nom de propriétaire. */
    private static List<SetOwner> owners(List<ItemRecord> copies) {
        return copies.stream()
                .map(r -> new SetOwner(r.id(), r.ownerType(), r.ownerId(), r.ownerName(), r.ownerClass(), r.folder(),
                        r.archived(), r.location(), r.locationLabel()))
                .sorted(Comparator.comparing(SetOwner::archived).thenComparing(o -> normalize(o.ownerName())))
                .toList();
    }

    /** Composition d'un set et propriétaires de chacun de ses objets (actifs et archivés). */
    public SetInfo setInfo(String setKey) {
        Snapshot s = current();
        Map<Integer, List<SetOwner>> owners = new HashMap<>();
        for (IndexedItem it : s.items()) {
            ItemRecord r = it.record();
            if (setKey.equals(r.item().setKey()) && r.item().setItemId() != null) {
                owners.computeIfAbsent(r.item().setItemId(), k -> new ArrayList<>()).add(new SetOwner(r.id(),
                        r.ownerType(), r.ownerId(), r.ownerName(), r.ownerClass(), r.folder(), r.archived(),
                        r.location(), r.locationLabel()));
            }
        }
        List<SetMember> members = new ArrayList<>();
        for (ItemDescriber.SetMemberDef m : describer.setMembers(setKey, s.itemLanguage())) {
            List<SetOwner> list = owners.getOrDefault(m.id(), List.of()).stream()
                    // actifs d'abord, puis par nom de propriétaire
                    .sorted(Comparator.comparing(SetOwner::archived).thenComparing(SetOwner::ownerName))
                    .toList();
            members.add(new SetMember(m.id(), m.name(), m.baseName(), m.code(), m.category(), m.categoryLabel(),
                    list));
        }
        if (members.isEmpty()) {
            throw new NotFoundException(Language.tr("Unknown set: ", "Set inconnu : ") + setKey);
        }
        return new SetInfo(setKey, describer.setName(setKey, s.itemLanguage()), members);
    }

    public ItemPage searchItems(ItemQuery query) {
        Snapshot s = current();
        List<List<String>> tokens = parseQuery(query.q());

        List<IndexedItem> base = new ArrayList<>();
        for (IndexedItem it : s.items()) {
            ItemRecord r = it.record();
            if ("active".equals(query.scope()) && r.archived()) {
                continue;
            }
            if ("archived".equals(query.scope()) && !r.archived()) {
                continue;
            }
            if (query.owner() != null && !query.owner().isBlank() && !r.ownerId().equals(query.owner())) {
                continue;
            }
            if (Boolean.TRUE.equals(query.ethereal()) && !r.item().ethereal()) {
                continue;
            }
            if (query.minSockets() != null && r.item().sockets() < query.minSockets()) {
                continue;
            }
            if (!matches(it.searchText(), tokens)) {
                continue;
            }
            base.add(it);
        }

        // facettes calculées avant les filtres catégorie / qualité
        Map<String, Facet> categories = new LinkedHashMap<>();
        Map<String, Facet> qualities = new LinkedHashMap<>();
        Map<String, Facet> owners = new LinkedHashMap<>();
        // types de base de la catégorie choisie (petit / grand / géant charme…), calculés avant le filtre par code ;
        // les bases de même nom (charme géant cm3 et charme Sunder cs2) forment un seul type
        Map<String, Set<String>> codesByLabel = new LinkedHashMap<>();
        Map<String, Integer> countByLabel = new HashMap<>();
        Set<String> wantedCodes = isBlank(query.code()) ? Set.of() : Set.of(query.code().split(","));
        List<ItemRecord> result = new ArrayList<>();
        for (IndexedItem it : base) {
            ItemRecord r = it.record();
            String quality = qualityFacetKey(r);
            boolean catOk = isBlank(query.category()) || query.category().equals(r.item().category());
            boolean qualOk = isBlank(query.quality()) || query.quality().equals(quality);
            if (qualOk) {
                increment(categories, r.item().category(), r.item().categoryLabel());
            }
            if (catOk) {
                increment(qualities, quality, r.item().qualityLabel());
            }
            if (catOk && qualOk && !isBlank(query.category())) {
                codesByLabel.computeIfAbsent(r.item().baseName(), k -> new TreeSet<>()).add(r.item().code());
                countByLabel.merge(r.item().baseName(), 1, Integer::sum);
            }
            boolean codeOk = wantedCodes.isEmpty() || wantedCodes.contains(r.item().code());
            if (catOk && qualOk && codeOk) {
                result.add(r);
                increment(owners, r.ownerId(), r.ownerName() + (r.archived() ? " (" + r.folder() + ")" : ""));
            }
        }

        result.sort(comparator(query.sort()));
        List<ItemGroup> entries = group(result);
        int size = Math.max(1, Math.min(query.size() <= 0 ? 100 : query.size(), 1000));
        int page = Math.max(0, query.page());
        int from = Math.min(entries.size(), page * size);
        int to = Math.min(entries.size(), from + size);
        return new ItemPage(result.size(), entries.size(), page, size, List.copyOf(entries.subList(from, to)),
                sortedFacets(categories, GameData.CATEGORIES.keySet().stream().toList()),
                sortedFacets(qualities, List.of("unique", "set", "runeword", "rare", "crafted", "magic", "tempered",
                        "superior", "normal", "inferior")),
                owners.values().stream().sorted(Comparator.comparingInt(Facet::count).reversed()).toList(),
                codesByLabel.entrySet().stream()
                        .map(e -> new Facet(String.join(",", e.getValue()), e.getKey(), countByLabel.get(e.getKey())))
                        .sorted(Comparator.comparing(Facet::key))
                        .toList());
    }

    private static String qualityFacetKey(ItemRecord r) {
        return r.item().runeword() ? "runeword" : r.item().quality();
    }

    private static boolean isBlank(String s) {
        return s == null || s.isBlank();
    }

    private static void increment(Map<String, Facet> map, String key, String label) {
        map.merge(key, new Facet(key, label, 1), (a, b) -> new Facet(a.key(), a.label(), a.count() + 1));
    }

    private static List<Facet> sortedFacets(Map<String, Facet> map, List<String> order) {
        List<Facet> list = new ArrayList<>(map.values());
        list.sort(Comparator.comparingInt(f -> {
            int i = order.indexOf(f.key());
            return i < 0 ? Integer.MAX_VALUE : i;
        }));
        return list;
    }

    /**
     * Regroupe les exemplaires d'un même unique, d'un même objet de set ou d'un même mot runique, à la place du premier d'entre eux dans
     * l'ordre de tri ; dans un groupe, les personnages actifs d'abord, puis par propriétaire.
     */
    private static List<ItemGroup> group(List<ItemRecord> sorted) {
        Map<String, List<ItemRecord>> byKey = new LinkedHashMap<>();
        for (ItemRecord r : sorted) {
            byKey.computeIfAbsent(groupKey(r), k -> new ArrayList<>()).add(r);
        }
        Comparator<ItemRecord> inGroup = Comparator.comparing(ItemRecord::archived)
                .thenComparing(r -> normalize(r.ownerName()))
                .thenComparing(ItemRecord::locationLabel);
        List<ItemGroup> out = new ArrayList<>(byKey.size());
        byKey.forEach((key, list) -> {
            if (list.size() > 1) {
                list.sort(inGroup);
            }
            out.add(new ItemGroup(key, List.copyOf(list)));
        });
        return out;
    }

    private static String groupKey(ItemRecord r) {
        if (r.item().uniqueId() != null) {
            return "unique:" + r.item().uniqueId();
        }
        if (r.item().setItemId() != null) {
            return "set:" + r.item().setItemId();
        }
        if (r.item().runeword()) {
            // un mot runique se reconnaît à son nom, quelle que soit la base
            return "runeword:" + normalize(r.item().name());
        }
        return "item:" + r.id();
    }

    private static Comparator<ItemRecord> comparator(String sort) {
        Comparator<ItemRecord> byName = Comparator.comparing(r -> normalize(r.item().name()));
        if ("owner".equals(sort)) {
            return Comparator.<ItemRecord, String>comparing(r -> normalize(r.ownerName())).thenComparing(byName);
        }
        if ("quality".equals(sort)) {
            List<String> order = List.of("unique", "set", "runeword", "rare", "crafted", "magic", "tempered",
                    "superior", "normal", "inferior");
            return Comparator.<ItemRecord>comparingInt(r -> {
                int i = order.indexOf(qualityFacetKey(r));
                return i < 0 ? 99 : i;
            }).thenComparing(byName);
        }
        if ("level".equals(sort)) {
            return Comparator.<ItemRecord>comparingInt(r -> r.item().levelReq() == null ? 0 : r.item().levelReq())
                    .reversed().thenComparing(byName);
        }
        return byName;
    }

    // ------------------------------------------------------------------ recherche texte

    /** Texte normalisé (minuscules, sans accents) pour la recherche. */
    static String normalize(String s) {
        if (s == null) {
            return "";
        }
        String n = Normalizer.normalize(s, Normalizer.Form.NFD).replaceAll("\\p{M}+", "");
        return n.toLowerCase(Locale.ROOT).replace('’', '\'').replace(' ', ' ');
    }

    /** Texte réduit à des mots séparés par une espace (ponctuation retirée), entouré d'espaces. */
    static String words(String s) {
        return " " + normalize(s).replaceAll("[^\\p{L}\\p{N}]+", " ").trim() + " ";
    }

    private static String searchText(ItemRecord r) {
        StringBuilder sb = new StringBuilder();
        appendItem(sb, r.item());
        sb.append('\n').append(r.ownerName()).append('\n').append(r.locationLabel());
        if (r.ownerClass() != null) {
            sb.append('\n').append(r.ownerClass());
        }
        if (r.archived()) {
            sb.append('\n').append(r.folder());
        }
        return words(sb.toString());
    }

    private static void appendItem(StringBuilder sb, DescribedItem d) {
        sb.append(d.name()).append('\n').append(d.baseName()).append('\n').append(d.code()).append('\n')
                .append(d.categoryLabel()).append('\n').append(d.qualityLabel()).append('\n');
        if (d.ethereal()) {
            sb.append("ethere ethereal\n");
        }
        if (d.sockets() > 0) {
            sb.append("serti socketed ").append(d.sockets()).append(" sockets\n");
        }
        d.properties().forEach(p -> sb.append(p).append('\n'));
        d.setBonuses().forEach(p -> sb.append(p).append('\n'));
        d.socketed().forEach(child -> appendItem(sb, child));
    }

    /**
     * Requête : mots séparés par des espaces (tous requis), "expressions exactes" entre guillemets,
     * alternatives avec |, exclusion avec -mot. Chaque mot est cherché en début de mot.
     */
    static List<List<String>> parseQuery(String q) {
        List<List<String>> result = new ArrayList<>();
        if (q == null || q.isBlank()) {
            return result;
        }
        String norm = normalize(q);
        List<String> terms = new ArrayList<>();
        StringBuilder cur = new StringBuilder();
        boolean quoted = false;
        for (char ch : norm.toCharArray()) {
            if (ch == '"') {
                quoted = !quoted;
                if (!quoted && !cur.isEmpty()) {
                    terms.add(cur.toString());
                    cur.setLength(0);
                }
            } else if (Character.isWhitespace(ch) && !quoted) {
                if (!cur.isEmpty()) {
                    terms.add(cur.toString());
                    cur.setLength(0);
                }
            } else {
                cur.append(ch);
            }
        }
        if (!cur.isEmpty()) {
            terms.add(cur.toString());
        }
        for (String t : terms) {
            List<String> alternatives = new ArrayList<>();
            for (String alt : t.split("\\|")) {
                String a = alt.trim();
                boolean negative = a.startsWith("-") && a.length() > 1;
                // recherche en début de mot : " ber" trouve « Ber » mais pas « béryl »
                String w = words(negative ? a.substring(1) : a).stripTrailing();
                if (!w.isBlank()) {
                    alternatives.add(negative ? "-" + w : w);
                }
            }
            if (!alternatives.isEmpty()) {
                result.add(alternatives);
            }
        }
        return result;
    }

    static boolean matchesForTest(String text, List<List<String>> tokens) {
        return matches(text, tokens);
    }

    private static boolean matches(String text, List<List<String>> tokens) {
        for (List<String> alternatives : tokens) {
            boolean any = false;
            for (String alt : alternatives) {
                if (alt.startsWith("-") && alt.length() > 1) {
                    if (!text.contains(alt.substring(1))) {
                        any = true;
                        break;
                    }
                } else if (text.contains(alt)) {
                    any = true;
                    break;
                }
            }
            if (!any) {
                return false;
            }
        }
        return true;
    }

    public Map<String, Integer> archiveCounts() {
        Map<String, Integer> counts = new HashMap<>();
        for (CharacterInfo c : characters()) {
            counts.merge(c.folder(), 1, Integer::sum);
        }
        return counts;
    }
}
