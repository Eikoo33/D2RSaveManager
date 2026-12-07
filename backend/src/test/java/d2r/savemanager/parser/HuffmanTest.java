package d2r.savemanager.parser;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import org.junit.jupiter.api.Test;

import d2r.savemanager.parser.BitReaderTest.BitWriter;

/** Codes d'objets compressés (D2R, version de sauvegarde &gt; 96). */
class HuffmanTest {

    /** quelques codes de la table du jeu : symbole, code (bit de poids fort d'abord), longueur */
    private static final Object[][] CODES = {
            {'r', 0b11100, 5}, {'3', 0b1101101, 7}, {'0', 0b11111011, 8}, {' ', 0b10, 2},
            {'u', 0b00001, 5}, {'a', 0b11110, 5}, {'p', 0b11001, 5}, {'j', 0b000101110, 9},
            {'z', 0b11011000, 8}, {'1', 0b1111100, 7},
    };

    private static void encode(BitWriter w, String text) {
        for (char c : text.toCharArray()) {
            Object[] code = find(c);
            w.writeMsbFirst((Integer) code[1], (Integer) code[2]);
        }
    }

    private static Object[] find(char c) {
        for (Object[] code : CODES) {
            if ((Character) code[0] == c) {
                return code;
            }
        }
        throw new IllegalArgumentException("symbole absent du test : " + c);
    }

    @Test
    void decodesFourCharacterCodes() {
        BitWriter w = new BitWriter();
        encode(w, "r30 ");
        encode(w, "uap ");
        BitReader r = new BitReader(w.bytes());
        assertEquals("r30 ", Huffman.decode(r));
        assertEquals("uap ", Huffman.decode(r));
        // 5+7+8+2 puis 5+5+5+2 bits
        assertEquals(39, r.bitPosition());
    }

    @Test
    void decodesTheLongestCode() {
        // « j » a le code le plus long (9 bits)
        BitWriter w = new BitWriter();
        encode(w, "jz1 ");
        assertEquals("jz1 ", Huffman.decode(new BitReader(w.bytes())));
    }

    @Test
    void failsOnTheOnlyNineBitPatternWithoutSymbol() {
        // la table couvre 511 des 512 motifs de 9 bits : 000101111 ne commence aucun code
        BitWriter w = new BitWriter();
        w.writeMsbFirst(0b000101111, 9);
        encode(w, "r30");
        SaveFormatException e = assertThrows(SaveFormatException.class, () -> Huffman.decode(new BitReader(w.bytes())));
        assertEquals("Code Huffman invalide", e.getMessage());
    }

    @Test
    void failsOnTruncatedData() {
        BitWriter w = new BitWriter();
        encode(w, "r3");
        // il manque deux symboles : les bits restants (bourrage du dernier octet) ne forment pas un code complet
        assertThrows(SaveFormatException.class, () -> Huffman.decode(new BitReader(w.bytes())));
    }
}
