package d2r.savemanager.gamedata;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import org.junit.jupiter.api.Test;

/** Textes localisés lus dans un fichier JSON de test (src/test/resources/testdata/strings.json). */
class StringTableTest {

    private static final StringTable STRINGS = StringTable.load("/testdata/strings.json");

    @Test
    void frenchTextWhenTranslated() {
        assertEquals("Traduit FR", STRINGS.get("Traduit", Language.FR));
        assertEquals("Translated", STRINGS.get("Traduit", Language.EN));
    }

    @Test
    void englishTextWhenTheTranslationIsEmpty() {
        assertEquals("English only", STRINGS.get("SansTraduction", Language.FR));
    }

    @Test
    void failsOnAMissingResource() {
        IllegalStateException e = assertThrows(IllegalStateException.class,
                () -> StringTable.load("/testdata/absent.json"));
        assertEquals("Ressource introuvable : /testdata/absent.json", e.getMessage());
    }
}
