package d2r.savemanager.persistence;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;

import org.junit.jupiter.api.Test;

/** Troncature des textes à la taille de leur colonne. */
class TextsTest {

    @Test
    void longTextIsCutToTheColumnSize() {
        assertEquals("abc", Texts.truncate("abcdef", 3));
    }

    @Test
    void textThatFitsIsKept() {
        assertEquals("abc", Texts.truncate("abc", 3));
        assertEquals("ab", Texts.truncate("ab", 3));
    }

    @Test
    void nullStaysNull() {
        assertNull(Texts.truncate(null, 3));
    }
}
