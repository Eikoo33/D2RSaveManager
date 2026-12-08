package d2r.savemanager.library;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.io.IOException;
import java.io.InputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Comparator;
import java.util.List;
import java.util.function.Function;

import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;

import d2r.savemanager.config.AppSettings;
import d2r.savemanager.describe.ItemDescriber;
import d2r.savemanager.gamedata.GameData;
import d2r.savemanager.gamedata.Language;
import d2r.savemanager.library.Models.Facet;
import d2r.savemanager.library.Models.ItemGroup;
import d2r.savemanager.library.Models.ItemPage;
import d2r.savemanager.library.Models.ItemRecord;
import d2r.savemanager.library.Models.SetOwner;
import d2r.savemanager.library.SaveLibrary.ItemQuery;
import d2r.savemanager.parser.D2iParser;
import d2r.savemanager.parser.D2sParser;
import d2r.savemanager.parser.TestSaves;

/** Recherche d'objets dans les sauvegardes de référence (src/test/resources/saves/), copiées dans un dossier temporaire. */
class SaveLibrarySearchTest {

    private static final List<String> REFERENCES = List.of("Eikar.d2s", "Lydia.d2s", "Mule-OneHand.d2s",
            "MuleItemIII.d2s", "MuleItemV.d2s", "MuleItemVI.d2s", "TotoI.d2s", "ModernSharedStashSoftCoreV2.d2i");

    private static final List<String> QUALITY_ORDER = List.of("unique", "set", "runeword", "rare", "crafted",
            "magic", "tempered", "superior", "normal", "inferior", "unknown");

    @TempDir
    static Path tmp;

    /** bibliothèque en lecture seule : un seul scan pour toute la classe */
    private static SaveLibrary library;

    @BeforeAll
    static void scan() throws IOException {
        Path saves = Files.createDirectories(tmp.resolve("saves"));
        for (String name : REFERENCES) {
            try (InputStream in = SaveLibrarySearchTest.class.getResourceAsStream("/saves/" + name)) {
                Files.write(saves.resolve(name), in.readAllBytes());
            }
        }
        // anneau de qualité hors des valeurs du jeu (fichier abîmé) : qualité inconnue
        Files.write(saves.resolve("Abime.d2s"), TestSaves.character(3, 3,
                TestSaves.itemList(TestSaves.completeItem("rin", 0, null)), new byte[0][], new byte[0][], null));
        GameData data = new GameData();
        AppSettings settings = new AppSettings(saves.toString(), "en", "en", tmp.resolve("settings.json").toString(),
                10, "^(Mule|Toto)", 2, false, "", true, 30, "22:00", false, "");
        library = new SaveLibrary(settings, data, new D2sParser(data), new D2iParser(data), new ItemDescriber(data),
                List.of());
    }

    @AfterAll
    static void english() {
        Language.setCurrent(Language.EN);
    }

    private static ItemPage search(String q, String category, String code, String quality, String owner,
                                   Boolean ethereal, Integer minSockets, String sort, int page, int size) {
        return library.searchItems(new ItemQuery(q, category, code, quality, "all", owner, ethereal, minSockets,
                sort, page, size));
    }

    /** toute la bibliothèque, triée par nom, sur une seule page */
    private static ItemPage all() {
        return search(null, null, null, null, null, null, null, "name", 0, 1000);
    }

    private static List<ItemRecord> records(ItemPage page) {
        return page.entries().stream().flatMap(g -> g.items().stream()).toList();
    }

    private static List<String> keys(List<Facet> facets) {
        return facets.stream().map(Facet::key).toList();
    }

    // --- filtres ---

    @Test
    void filtreDesObjetsEtheres() {
        ItemPage page = search(null, null, null, null, null, true, null, "name", 0, 1000);

        assertTrue(page.total() > 0);
        assertTrue(page.total() < all().total());
        assertTrue(records(page).stream().allMatch(r -> r.item().ethereal()));
        assertEquals(all().total(), search(null, null, null, null, null, false, null, "name", 0, 1000).total());
    }

    @Test
    void filtreDuNombreMinimalDeSockets() {
        ItemPage page = search(null, null, null, null, null, null, 4, "name", 0, 1000);

        // Ice, Spirit, Insight ×2 : mots runiques à 4 sockets
        assertEquals(4, page.total());
        assertTrue(records(page).stream().allMatch(r -> r.item().sockets() >= 4));
    }

    @Test
    void filtresVidesOuBlancsNeFiltrentPas() {
        ItemPage blank = search("  ", " ", "", " ", "  ", null, null, "name", 0, 1000);

        assertEquals(all().total(), blank.total());
        assertEquals(all().categories(), blank.categories());
        assertEquals(List.of(), blank.codes());
        assertEquals(all().total(), search(null, null, null, null, "", null, null, "name", 0, 1000).total());
    }

    @Test
    void rechercheTexteEtExemplairesRegroupes() {
        ItemPage page = search("harlequin", null, null, null, null, null, null, "name", 0, 1000);

        assertEquals(3, page.total());
        assertEquals(1, page.entryTotal());
        ItemGroup group = page.entries().get(0);
        assertEquals("unique:248", group.key());
        assertEquals(List.of("Eikar", "Shared stash SC", "Shared stash SC"),
                group.items().stream().map(ItemRecord::ownerName).toList());
    }

    @Test
    void exemplairesDUnUniqueTriesParProprietaire() {
        List<SetOwner> owners = library.uniqueInfo(248).owners();

        assertEquals(List.of("Eikar", "Shared stash SC", "Shared stash SC"), owners.stream().map(SetOwner::ownerName).toList());
    }

    @Test
    void filtresDeCategorieEtDeQualiteEtLeursFacettes() {
        ItemPage page = search(null, "ring", null, "unique", null, null, null, "name", 0, 1000);

        assertTrue(page.total() > 0);
        assertTrue(records(page).stream()
                .allMatch(r -> r.item().category().equals("ring") && r.item().quality().equals("unique")));
        // catégories : comptées parmi les uniques ; qualités : parmi les anneaux
        ItemPage uniques = search(null, null, null, "unique", null, null, null, "name", 0, 1000);
        assertEquals(keys(uniques.categories()), keys(page.categories()));
        ItemPage rings = search(null, "ring", null, null, null, null, null, "name", 0, 1000);
        assertEquals(keys(rings.qualities()), keys(page.qualities()));
        assertEquals(List.of(new Facet("rin", "Ring", page.total())), page.codes());
        assertEquals(List.of("unique", "rare", "unknown"), keys(rings.qualities()));
    }

    @Test
    void filtreParCodeApresLaFacetteDesTypes() {
        ItemPage page = search(null, "char", "cm3", null, null, null, null, "name", 0, 1000);
        ItemPage charms = search(null, "char", null, null, null, null, null, "name", 0, 1000);

        assertTrue(page.total() > 0);
        assertTrue(records(page).stream().allMatch(r -> r.item().code().equals("cm3")));
        // les types de charmes sont comptés avant le filtre par code
        assertEquals(charms.codes(), page.codes());
        // charme géant (cm3) et charme Sunder (cs2) : même nom de base, un seul type
        assertEquals(List.of("cm1", "cm2", "cm3,cs2"), keys(page.codes()));
        assertEquals(charms.total(), page.codes().stream().mapToInt(Facet::count).sum());
        // le type « charme géant » cherche ses deux codes
        Facet grand = page.codes().get(2);
        assertTrue(page.total() < grand.count());
        assertEquals(grand.count(), search(null, "char", grand.key(), null, null, null, null, "name", 0, 1000).total());
    }

    @Test
    void qualiteInconnueEnDernierDesFacettes() {
        List<String> qualities = keys(all().qualities());

        assertEquals("unknown", qualities.get(qualities.size() - 1));
        assertEquals(qualities.stream().sorted(Comparator.comparingInt(QUALITY_ORDER::indexOf)).toList(), qualities);
    }

    // --- pagination ---

    @Test
    void taillesDePageBornees() {
        int entries = all().entryTotal();

        ItemPage byDefault = search(null, null, null, null, null, null, null, "name", 0, 0);
        assertEquals(100, byDefault.size());
        assertEquals(100, byDefault.entries().size());
        assertEquals(1000, search(null, null, null, null, null, null, null, "name", 0, 5000).size());
        ItemPage first = search(null, null, null, null, null, null, null, "name", -1, 2);
        assertEquals(0, first.page());
        assertEquals(all().entries().subList(0, 2), first.entries());
        ItemPage beyond = search(null, null, null, null, null, null, null, "name", entries, 2);
        assertEquals(List.of(), beyond.entries());
        assertEquals(entries, beyond.entryTotal());
    }

    // --- tris ---

    /** vrai si le premier exemplaire de chaque ligne suit l'ordre donné (une ligne prend la place de son premier) */
    private static boolean sorted(ItemPage page, Comparator<ItemRecord> order) {
        List<ItemRecord> firsts = page.entries().stream()
                .map(g -> g.items().stream().min(order).orElseThrow()).toList();
        for (int i = 1; i < firsts.size(); i++) {
            if (order.compare(firsts.get(i - 1), firsts.get(i)) > 0) {
                return false;
            }
        }
        return true;
    }

    private static final Comparator<ItemRecord> BY_NAME = Comparator.comparing(r -> SaveLibrary.normalize(r.item().name()));

    private static ItemPage sortedBy(String sort) {
        return search(null, null, null, null, null, null, null, sort, 0, 1000);
    }

    @Test
    void triParProprietaire() {
        Function<ItemRecord, String> owner = r -> SaveLibrary.normalize(r.ownerName());
        Comparator<ItemRecord> order = Comparator.comparing(owner).thenComparing(BY_NAME);

        assertTrue(sorted(sortedBy("owner"), order));
        assertFalse(sorted(sortedBy("name"), order));
    }

    @Test
    void triParQualite() {
        Comparator<ItemRecord> order = Comparator.<ItemRecord>comparingInt(r -> QUALITY_ORDER.indexOf(
                r.item().runeword() ? "runeword" : r.item().quality())).thenComparing(BY_NAME);

        ItemPage page = sortedBy("quality");

        assertTrue(sorted(page, order));
        assertFalse(sorted(sortedBy("name"), order));
        // la qualité inconnue vient après toutes les autres
        assertEquals("unknown", page.entries().get(page.entries().size() - 1).items().get(0).item().quality());
    }

    @Test
    void triParNiveauRequisDecroissant() {
        Comparator<ItemRecord> order = Comparator.<ItemRecord>comparingInt(
                r -> r.item().levelReq() == null ? 0 : r.item().levelReq()).reversed().thenComparing(BY_NAME);

        ItemPage page = sortedBy("level");

        assertTrue(sorted(page, order));
        assertFalse(sorted(sortedBy("name"), order));
        // sans niveau requis (Crescent Moon, Edge…) : en fin de liste
        assertEquals(null, page.entries().get(page.entries().size() - 1).items().get(0).item().levelReq());
    }

    // --- requêtes texte ---

    @Test
    void requetesTexteParticulieres() {
        String text = SearchTestAccess.words("Rune Ber · Charme mineur");

        // expression vide, espaces doublés : ignorés
        assertTrue(SearchTestAccess.matches(text, "\"\" ber   rune"));
        // un tiret seul, de la ponctuation seule ou une alternative vide ne cherchent rien
        assertTrue(SearchTestAccess.matches(text, "- !!! |"));
        // exclusion d'un mot absent : retenu ; d'un mot présent : écarté
        assertTrue(SearchTestAccess.matches(text, "rune -jah"));
        assertTrue(SearchTestAccess.matches(text, "jah|-zod"));
        assertFalse(SearchTestAccess.matches(text, "jah|-ber"));
        assertEquals(0, search("zzzz-introuvable", null, null, null, null, null, null, "name", 0, 1000).total());
    }
}
