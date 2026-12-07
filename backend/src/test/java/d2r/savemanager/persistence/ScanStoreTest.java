package d2r.savemanager.persistence;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.attribute.FileTime;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Comparator;
import java.util.List;
import java.util.stream.Collectors;

import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import org.springframework.data.domain.Page;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.Models.CharacterInfo;
import d2r.savemanager.library.Models.StashInfo;
import d2r.savemanager.library.OwnerSource;
import d2r.savemanager.library.SaveLibrary;
import d2r.savemanager.library.ScanResult;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.parser.ParsedItem;

/**
 * Enregistrement des scans en base, sur une base H2 en mémoire amorcée sans Spring (voir {@link H2Jpa}), à partir
 * d'un vrai scan d'une copie des sauvegardes de référence.
 */
class ScanStoreTest {

    /** données du jeu : longues à charger, partagées par tous les tests de la classe */
    private static final GameData DATA = new GameData();
    /** toutes les sauvegardes de référence (src/test/resources/saves/) */
    private static final List<String> SAVES = List.of("Eikar.d2s", "Lydia.d2s", "Mule-OneHand.d2s",
            "MuleItemIII.d2s", "MuleItemV.d2s", "MuleItemVI.d2s", "TotoI.d2s", "ModernSharedStashSoftCoreV2.d2i");

    @TempDir
    Path tmp;

    private H2Jpa jpa;
    private ScanStore store;
    private final List<ScanResult> scans = new ArrayList<>();
    private Path saves;
    private SaveLibrary library;

    @BeforeEach
    void setUp() throws IOException {
        saves = Files.createDirectories(tmp.resolve("saves"));
        for (String name : SAVES) {
            Files.write(saves.resolve(name), reference(name));
        }
        library = library(saves, "en", "en");
        jpa = new H2Jpa();
        store = new ScanStore(jpa.runs(), new ItemDescriber(DATA), DATA);
        store.em = jpa.em;
    }

    /** octets d'une sauvegarde de référence */
    private static byte[] reference(String name) throws IOException {
        try (InputStream in = ScanStoreTest.class.getResourceAsStream("/saves/" + name)) {
            return in.readAllBytes();
        }
    }

    /** bibliothèque sur {@code dir}, dans les langues données ; ses scans sont recueillis dans {@code scans} */
    private SaveLibrary library(Path dir, String language, String itemLanguage) {
        AppSettings settings = new AppSettings(dir.toString(), language, itemLanguage,
                tmp.resolve("settings-" + language + "-" + itemLanguage + ".json").toString(), 10, "^(Mule|Toto)", 2,
                false, "", true, 30, "22:00", false, "");
        return new SaveLibrary(settings, DATA, new D2sParser(DATA), new D2iParser(DATA), new ItemDescriber(DATA),
                List.of(scans::add));
    }

    @AfterEach
    void tearDown() {
        jpa.close();
        Language.setCurrent(Language.EN);
    }

    /** scanne la copie des sauvegardes et enregistre le résultat en base, dans une transaction */
    private ScanResult scanAndStore() {
        return scanAndStore(library);
    }

    private ScanResult scanAndStore(SaveLibrary lib) {
        lib.refresh(ScanResult.MANUAL);
        ScanResult result = scans.getLast();
        store(result);
        return result;
    }

    private void store(ScanResult result) {
        jpa.inTransaction(() -> store.onScan(result));
    }

    /** dernier scan historisé */
    private ScanRun lastRun() {
        return query("select r from ScanRun r order by r.id desc", ScanRun.class).getFirst();
    }

    private long count(String entity) {
        return query("select count(e) from " + entity + " e", Long.class).getFirst();
    }

    private <T> List<T> query(String jpql, Class<T> type) {
        return jpa.em.createQuery(jpql, type).getResultList();
    }

    @Test
    void firstScanIsHistorizedAsAFullRewrite() {
        ScanResult result = scanAndStore();

        ScanRun run = query("select r from ScanRun r", ScanRun.class).getFirst();
        assertEquals(List.of(1L, "MANUAL", tmp.resolve("saves").toString(), "en", "en", "1-dev", result.fingerprint()),
                List.of(run.getId(), run.getTriggerType(), run.getSavesDir(), run.getLanguage(),
                        run.getItemLanguage(), run.getBuild(), run.getFingerprint()));
        assertEquals(Instant.ofEpochMilli(result.startedAt()), run.getStartedAt());
        assertEquals(result.durationMs(), run.getDurationMs());
        assertEquals(List.of(7, 1, 399, 0), List.of(run.getCharacterCount(), run.getStashCount(),
                run.getItemCount(), run.getErrorCount()));
        assertEquals(List.of(8, 0, 8, 0), List.of(run.getWrittenFiles(), run.getRemovedFiles(),
                run.getReparsedFiles(), run.getCachedFiles()));
        assertTrue(run.isChanged());
        assertTrue(run.isFullRewrite());
        assertEquals(String.join("\n", "REWRITTEN\t/Eikar", "REWRITTEN\t/Lydia",
                "REWRITTEN\t/ModernSharedStashSoftCoreV2.d2i", "REWRITTEN\t/Mule-OneHand", "REWRITTEN\t/MuleItemIII",
                "REWRITTEN\t/MuleItemV", "REWRITTEN\t/MuleItemVI", "REWRITTEN\t/TotoI"), run.getDetails());
    }

    @Test
    void eachFileIsWrittenWithItsSignature() {
        ScanResult result = scanAndStore();

        List<SaveFileEntity> files = query("select f from SaveFileEntity f order by f.ownerId", SaveFileEntity.class);
        assertEquals(result.sources().stream().map(s -> s.ownerId() + " " + s.signature()).sorted().toList(),
                files.stream().map(f -> f.getOwnerId() + " " + f.getSignature()).toList());
        assertEquals("character 52 2411 null", joined(query("select f.ownerType, f.itemCount, f.size, f.error"
                + " from SaveFileEntity f where f.ownerId = '/Lydia'", Object[].class).getFirst()));
        assertEquals(tmp.resolve("saves/ModernSharedStashSoftCoreV2.d2i").toString(), query(
                "select f.path from SaveFileEntity f where f.ownerType = 'stash'", String.class).getFirst());
    }

    @Test
    void charactersKeepTheirRawReading() {
        scanAndStore();

        CharacterEntity lydia = jpa.em.find(CharacterEntity.class, "/Lydia");
        assertEquals(List.of("/Lydia", "Lydia", ""), List.of(lydia.getId(), lydia.getName(), lydia.getFolder()));
        // niveau, mercenaire, date de sauvegarde écrite par le jeu, objets lus (potions comprises) et listés
        assertEquals(List.of(94, true, 1795183695L, 52, 40, "Lydia.d2s", "Amazon"), Arrays.asList(query(
                "select c.level, c.hasMercenary, c.lastSaveTime, c.rawItemCount, c.itemCount, c.files, c.className"
                        + " from CharacterEntity c where c.id = '/Lydia'", Object[].class).getFirst()));
        assertEquals(7L, query("select count(c) from CharacterEntity c", Long.class).getFirst());
    }

    @Test
    void sharedStashIsWrittenWithItsTabs() {
        scanAndStore();

        StashEntity stash = jpa.em.find(StashEntity.class, "/ModernSharedStashSoftCoreV2.d2i");
        assertEquals("/ModernSharedStashSoftCoreV2.d2i", stash.getId());
        assertEquals(List.of(5, true, 197, 187, 8), Arrays.asList(query("select s.normalTabs, s.materialsTab,"
                + " s.rawItemCount, s.itemCount, s.tabCount from StashEntity s", Object[].class).getFirst()));
        // seuls les onglets normaux ont un numéro ; l'onglet matériaux et la chronique n'en ont pas
        assertEquals(List.of(
                        "0 normal 1 2500000 38", "1 normal 2 2500000 24", "2 normal 3 2500000 6",
                        "3 normal 4 2171529 0", "4 normal 5 0 38", "5 materials null 0 91", "6 chronicle null 0 0"),
                query("select t.tabIndex, t.typeName, t.number, t.gold, t.itemCount from StashTabEntity t"
                        + " order by t.tabIndex", Object[].class).stream().map(ScanStoreTest::joined).toList());
        assertEquals(List.of("/ModernSharedStashSoftCoreV2.d2i"),
                query("select distinct t.stashId from StashTabEntity t", String.class));
    }

    private static String joined(Object[] row) {
        return Arrays.stream(row).map(String::valueOf).collect(Collectors.joining(" "));
    }

    @Test
    void everyItemIsWrittenIncludingUnlistedAndSocketedOnes() {
        scanAndStore();

        // par fichier : lignes écrites, objets listés par l'API, objets sertis
        assertEquals(List.of("/Eikar 40 31 2", "/Lydia 59 40 7", "/ModernSharedStashSoftCoreV2.d2i 222 187 25",
                        "/Mule-OneHand 33 22 7", "/MuleItemIII 32 28 0", "/MuleItemV 36 32 0", "/MuleItemVI 36 32 0",
                        "/TotoI 31 27 0"),
                query("select i.ownerId, count(i), sum(case when i.listed then 1 else 0 end),"
                        + " sum(case when i.parentId is not null then 1 else 0 end)"
                        + " from ItemEntity i group by i.ownerId order by i.ownerId", Object[].class).stream()
                        .map(ScanStoreTest::joined).toList());
    }

    @Test
    void socketedItemsFollowTheirParent() {
        scanAndStore();

        ItemEntity bow = jpa.em.find(ItemEntity.class, "/Lydia#50");
        assertEquals("/Lydia#50", bow.getId());
        assertEquals(List.of("amb", "Ice", "Matriarchal Bow", true, 4, 4, "equipped", 4, 1, 4, "Lydia", "Amazon"),
                Arrays.asList(query("select i.code, i.name, i.baseName, i.runeword, i.sockets, i.socketedCount,"
                        + " i.location, i.posX, i.rawMode, i.rawBodyLocation, i.ownerName, i.ownerClass"
                        + " from ItemEntity i where i.id = '/Lydia#50'", Object[].class).getFirst()));
        // runes serties : une ligne chacune, rattachée à l'arc, non listée, dans la langue de l'interface
        assertEquals(List.of("/Lydia#50/s0 0 Amn Rune false socketed Socketed",
                        "/Lydia#50/s1 1 Shael Rune false socketed Socketed",
                        "/Lydia#50/s2 2 Jah Rune false socketed Socketed",
                        "/Lydia#50/s3 3 Lo Rune false socketed Socketed"),
                query("select i.id, i.socketIndex, i.name, i.listed, i.location, i.locationLabel from ItemEntity i"
                        + " where i.parentId = '/Lydia#50' order by i.id", Object[].class).stream()
                        .map(ScanStoreTest::joined).toList());
    }

    @Test
    void itemsKeepTheirDescriptionAndRawReading() {
        scanAndStore();

        Object[] charm = query("select i.code, i.name, i.quality, i.rawFileIndex, i.levelReq, i.properties, i.json,"
                + " i.rarePrefixes from ItemEntity i where i.id = '/Eikar#0'", Object[].class).getFirst();
        assertEquals(List.of("cm3", "Flame Rift", "unique", 402, 75,
                        "Monster Fire Immunity is Sundered\nFire Resist -70%", "0,0,0"),
                List.of(charm[0], charm[1], charm[2], charm[3], charm[4], charm[5], charm[7]));
        assertTrue(((String) charm[6]).contains("\"name\":\"Flame Rift\""), (String) charm[6]);
    }

    @Test
    void rawStatsAreWrittenWithTheirListAndName() {
        scanAndStore();

        // rangs consécutifs : propriétés de l'objet, puis celles du mot runique
        assertEquals(List.of("0 item 188 item_addskill_tab 3", "1 runeword 17 item_maxdamage_percent 192",
                        "2 runeword 18 item_mindamage_percent 192", "3 runeword 151 item_aura 18",
                        "4 runeword 198 item_skillonhit 25", "5 runeword 199 item_skillonlevelup 100",
                        "6 runeword 239 item_find_gold_perlevel 25", "7 runeword 331 passive_cold_mastery 28",
                        "8 runeword 335 passive_cold_pierce 20"),
                stats("/Lydia#50"));
        // bonus de set : une liste par nombre de pièces portées
        assertEquals(List.of("set1", "set2"), query("select distinct s.list from ItemStatEntity s"
                + " where s.itemId = '/Lydia#3' and s.list <> 'item' order by s.list", String.class));
        assertEquals(List.of("/Lydia"), query("select distinct s.ownerId from ItemStatEntity s"
                + " where s.itemId = '/Lydia#3'", String.class));
    }

    private List<String> stats(String itemId) {
        return query("select s.id, s.list, s.statId, s.statName, s.value from ItemStatEntity s where s.itemId = '"
                + itemId + "'", Object[].class).stream()
                .sorted(Comparator.comparingInt(row -> Integer.parseInt(((String) row[0]).substring(itemId.length() + 1))))
                .map(row -> ((String) row[0]).substring(itemId.length() + 1) + " " + row[1] + " " + row[2] + " "
                        + row[3] + " " + row[4])
                .toList();
    }

    @Test
    void historyListsTheMostRecentScanFirst() {
        scanAndStore();
        scanAndStore();
        scanAndStore();

        Page<ScanRun> page = jpa.inTransaction(() -> store.history(0, 2));

        assertEquals(List.of(3L, 2L), page.getContent().stream().map(ScanRun::getId).toList());
        assertEquals(3, page.getTotalElements());
    }

    // ---- scans suivants : mise à jour fichier par fichier, réécriture complète

    @Test
    void unchangedScanWritesNothing() {
        scanAndStore();

        scanAndStore();

        ScanRun run = lastRun();
        assertEquals(2L, run.getId());
        assertFalse(run.isChanged());
        assertFalse(run.isFullRewrite());
        assertEquals(List.of(0, 0, 0, 8), List.of(run.getWrittenFiles(), run.getRemovedFiles(),
                run.getReparsedFiles(), run.getCachedFiles()));
        assertNull(run.getDetails());
        // rien n'a été réécrit : tout vient encore du premier scan
        assertEquals(List.of(1L), query("select distinct i.scanId from ItemEntity i", Long.class));
    }

    @Test
    void onlyNewModifiedAndRemovedFilesAreWritten() throws IOException {
        scanAndStore();
        Path lydia = saves.resolve("Lydia.d2s");
        Files.setLastModifiedTime(lydia, FileTime.fromMillis(Files.getLastModifiedTime(lydia).toMillis() + 60_000));
        Files.write(Files.createDirectories(saves.resolve("Archive")).resolve("Lydia.d2s"), reference("Lydia.d2s"));
        Files.delete(saves.resolve("TotoI.d2s"));

        scanAndStore();

        ScanRun run = lastRun();
        assertTrue(run.isChanged());
        assertFalse(run.isFullRewrite());
        assertEquals(List.of(2, 1), List.of(run.getWrittenFiles(), run.getRemovedFiles()));
        assertEquals(List.of("MODIFIED\t/Lydia", "NEW\tArchive/Lydia", "REMOVED\t/TotoI"),
                Arrays.stream(run.getDetails().split("\n")).sorted().toList());
        // fichier modifié : réécrit une seule fois, par le second scan ; les autres gardent leur premier scan
        assertEquals(List.of("/Eikar 1 40", "/Lydia 2 59", "Archive/Lydia 2 59"), query(
                "select i.ownerId, max(i.scanId), count(i) from ItemEntity i where i.ownerId in"
                        + " ('/Eikar', '/Lydia', 'Archive/Lydia') group by i.ownerId order by i.ownerId",
                Object[].class).stream().map(ScanStoreTest::joined).toList());
        assertEquals(jpa.em.find(SaveFileEntity.class, "/Lydia").getSignature(), scans.getLast().sources().stream()
                .filter(src -> src.ownerId().equals("/Lydia")).findFirst().orElseThrow().signature());
        // fichier disparu : plus rien de lui en base
        for (String entity : List.of("SaveFileEntity e where e.ownerId", "CharacterEntity e where e.id",
                "ItemEntity e where e.ownerId", "ItemStatEntity e where e.ownerId")) {
            assertEquals(0L, query("select count(e) from " + entity + " = '/TotoI'", Long.class).getFirst(), entity);
        }
    }

    @Test
    void removedStashLosesItsTabs() throws IOException {
        scanAndStore();
        Files.delete(saves.resolve("ModernSharedStashSoftCoreV2.d2i"));

        scanAndStore();

        assertEquals("REMOVED\t/ModernSharedStashSoftCoreV2.d2i", lastRun().getDetails());
        assertEquals(List.of(0L, 0L, 0L), List.of(count("StashEntity"), count("StashTabEntity"),
                query("select count(i) from ItemEntity i where i.ownerType = 'stash'", Long.class).getFirst()));
    }

    @Test
    void anotherInterfaceLanguageRewritesEverything() {
        scanAndStore();

        scanAndStore(library(saves, "fr", "en"));

        assertFullRewrite("fr", "en");
        // libellé des objets sertis : langue de l'interface
        assertEquals(List.of("Serti"), query("select distinct i.locationLabel from ItemEntity i"
                + " where i.parentId is not null", String.class));
    }

    @Test
    void anotherItemLanguageRewritesEverything() {
        scanAndStore();

        scanAndStore(library(saves, "en", "fr"));

        assertFullRewrite("en", "fr");
        assertEquals("La Faille ardente", query("select i.name from ItemEntity i where i.id = '/Eikar#0'",
                String.class).getFirst());
    }

    @Test
    void anotherSavesFolderRewritesEverything() throws IOException {
        scanAndStore();
        Path other = Files.createDirectories(tmp.resolve("other"));
        for (String name : SAVES) {
            Files.copy(saves.resolve(name), other.resolve(name));
        }

        scanAndStore(library(other, "en", "en"));

        assertFullRewrite("en", "en");
        assertEquals(other.toString(), lastRun().getSavesDir());
    }

    @Test
    void anotherApplicationVersionRewritesEverything() {
        scanAndStore();
        // dernier scan ayant écrit en base : une autre version de l'application
        jpa.inTransaction(() -> {
            ScanRun old = new ScanRun(Instant.now(), 0, "MANUAL", saves.toString(), "en", "en", "1-0.16.0", "f",
                    0, 0, 0, 0);
            old.written(1, 0);
            jpa.em.persist(old);
        });

        scanAndStore();

        assertFullRewrite("en", "en");
    }

    /** le dernier scan a tout réécrit, sans doublon, dans ces langues */
    private void assertFullRewrite(String language, String itemLanguage) {
        ScanRun run = lastRun();
        assertTrue(run.isFullRewrite());
        assertEquals(List.of(language, itemLanguage, 8), List.of(run.getLanguage(), run.getItemLanguage(),
                run.getWrittenFiles()));
        assertTrue(run.getDetails().lines().allMatch(line -> line.startsWith("REWRITTEN\t")), run.getDetails());
        assertEquals(List.of(8L, 7L, 1L, 7L, 489L), List.of(count("SaveFileEntity"), count("CharacterEntity"),
                count("StashEntity"), count("StashTabEntity"), count("ItemEntity")));
        assertEquals(List.of(run.getId()), query("select distinct i.scanId from ItemEntity i", Long.class));
    }

    @Test
    void historyKeepsTheLast2000ScansAndEveryScanThatWrote() {
        scanAndStore(); // 1 : a écrit
        scanAndStore(); // 2 : sans changement
        jpa.inTransaction(() -> jpa.em.createNativeQuery("alter table scan_run alter column id restart with 2002")
                .executeUpdate());

        scanAndStore(); // 2002 : retire les scans sans changement jusqu'au 2

        assertEquals(List.of(1L, 2002L), query("select r.id from ScanRun r order by r.id", Long.class));
    }

    @Test
    void historyIsNotTrimmedBefore2000Scans() {
        scanAndStore();
        scanAndStore();
        jpa.inTransaction(() -> jpa.em.createNativeQuery("alter table scan_run alter column id restart with 2001")
                .executeUpdate());

        scanAndStore(); // 2001 : ne retirerait que les scans jusqu'au 1, qui a écrit

        assertEquals(List.of(1L, 2L, 2001L), query("select r.id from ScanRun r order by r.id", Long.class));
    }

    @Test
    void buildStampIsTheFormatAndTheApplicationVersion() {
        assertEquals("1-0.18.0", ScanStore.buildStamp(new ByteArrayInputStream(
                "artifactId=d2r-save-manager\nversion=0.18.0\n".getBytes())));
    }

    @Test
    void buildStampOutsideTheJarIsDev() {
        assertEquals("1-dev", ScanStore.buildStamp(null));
        assertEquals("1-dev", ScanStore.buildStamp(new ByteArrayInputStream("artifactId=x\n".getBytes())));
    }

    @Test
    void unreadablePomPropertiesGiveDev() {
        InputStream failing = new InputStream() {
            @Override
            public int read() throws IOException {
                throw new IOException("lecture impossible");
            }
        };

        assertEquals("1-dev", ScanStore.buildStamp(failing));
    }

    // ---- erreurs et cas limites

    @Test
    void unreadableCharacterIsWrittenWithItsError() throws IOException {
        Files.write(saves.resolve("Broken.d2s"), new byte[] {1, 2, 3, 4});

        scanAndStore();

        ScanRun run = lastRun();
        assertEquals(1, run.getErrorCount());
        String error = scans.getLast().characters().stream().filter(c -> c.id().equals("/Broken")).findFirst()
                .orElseThrow().error();
        // erreurs de lecture en tête du détail
        assertTrue(run.getDetails().startsWith("ERROR\t/Broken\t" + error + "\n"), run.getDetails());
        assertEquals(List.of(error, error), List.of(
                query("select f.error from SaveFileEntity f where f.ownerId = '/Broken'", String.class).getFirst(),
                query("select c.error from CharacterEntity c where c.id = '/Broken'", String.class).getFirst()));
        assertEquals("0 false 0", joined(query("select c.lastSaveTime, c.hasMercenary, c.rawItemCount"
                + " from CharacterEntity c where c.id = '/Broken'", Object[].class).getFirst()));
    }

    @Test
    void unreadableStashIsWrittenWithoutTabs() {
        StashInfo info = new StashInfo("/Lost.d2i", "Lost", "", false, "Lost.d2i", 0, 0, 0, "Accès refusé", 0,
                false, 0, 0, 0, 0, 0, 0, 0);
        OwnerSource source = new OwnerSource("stash", "/Lost.d2i", "Lost.d2i", 0, -1, "0:-1", 99, null, info,
                "Accès refusé", List.of());

        store(result(List.of(), List.of(info), List.of(source)));

        assertEquals("ERROR\t/Lost.d2i\tAccès refusé\nREWRITTEN\t/Lost.d2i", lastRun().getDetails());
        assertEquals("Accès refusé", query("select s.error from StashEntity s", String.class).getFirst());
        assertEquals("Accès refusé", query("select f.error from SaveFileEntity f", String.class).getFirst());
        assertEquals(0L, count("StashTabEntity"));
    }

    @Test
    void unknownTabTypeIsWrittenAsUnknown() throws IOException {
        byte[] bytes = reference("ModernSharedStashSoftCoreV2.d2i");
        bytes[20] = 3; // type (u8) du premier onglet, octet 20 de son en-tête
        Files.write(saves.resolve("ModernSharedStashSoftCoreV2.d2i"), bytes);

        scanAndStore();

        assertEquals("unknown 3 null", joined(query("select t.typeName, t.type, t.number from StashTabEntity t"
                + " where t.tabIndex = 0", Object[].class).getFirst()));
        // le premier onglet normal est alors le deuxième du fichier
        assertEquals(1, query("select t.number from StashTabEntity t where t.tabIndex = 1", Integer.class)
                .getFirst());
    }

    @Test
    void statUnknownToTheGameHasNoName() {
        library.refresh(ScanResult.MANUAL);
        ScanResult result = scans.getLast();
        OwnerSource.SourceItem charm = result.sources().stream().filter(src -> src.ownerId().equals("/Eikar"))
                .findFirst().orElseThrow().items().getFirst();
        charm.raw().stats.add(new ParsedItem.Stat(9999, 0, 7));

        store(result);

        assertEquals("item 9999 null 7", joined(query("select s.list, s.statId, s.statName, s.value"
                + " from ItemStatEntity s where s.itemId = '/Eikar#0' and s.statId = 9999", Object[].class)
                .getFirst()));
    }

    @Test
    void errorMessagesStayOnOneDetailLine() {
        store(result(List.of(brokenCharacter("/Broken", "en-tête\tinvalide\nà l'octet 12")), List.of(), List.of()));

        assertEquals("ERROR\t/Broken\ten-tête invalide à l'octet 12", lastRun().getDetails());
        assertEquals(1, lastRun().getErrorCount());
        assertFalse(lastRun().isChanged());
    }

    @Test
    void detailsAreTruncatedToTheColumnSize() {
        // 2e ligne trop longue : le détail s'arrête sur « … », les lignes suivantes sont ignorées
        store(result(List.of(brokenCharacter("/A", "court"), brokenCharacter("/B", "x".repeat(3900)),
                brokenCharacter("/C", "court")), List.of(), List.of()));

        assertEquals("ERROR\t/A\tcourt\n…", lastRun().getDetails());
        assertEquals(3, lastRun().getErrorCount());
    }

    @Test
    void detailsTooLongFromTheFirstLineAreOnlyAnEllipsis() {
        store(result(List.of(brokenCharacter("/A", "x".repeat(3900))), List.of(), List.of()));

        assertEquals("…", lastRun().getDetails());
    }

    @Test
    void detailsFillUpToTheColumnSize() {
        // « ERROR\t/A\t » (9 caractères) + message : 3 899 caractères, plus le saut de ligne compté : la limite
        store(result(List.of(brokenCharacter("/A", "x".repeat(3899 - 9))), List.of(), List.of()));

        assertEquals("ERROR\t/A\t" + "x".repeat(3890), lastRun().getDetails());
    }

    /** personnage illisible, tel que le scan le décrit */
    private static CharacterInfo brokenCharacter(String id, String error) {
        return new CharacterInfo(id, id.substring(1), "", false, -1, "?", 0, false, false, false, false, 0, "", 0,
                0, 0, 0, 0, List.of(), error, false);
    }

    /** scan construit à la main */
    private ScanResult result(List<CharacterInfo> characters, List<StashInfo> stashes, List<OwnerSource> sources) {
        return new ScanResult(ScanResult.MANUAL, 0, 0, saves, Language.EN, true, "f", characters, stashes, List.of(),
                Language.EN, sources, 0, 0);
    }
}
