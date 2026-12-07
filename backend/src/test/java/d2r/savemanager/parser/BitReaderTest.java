package d2r.savemanager.parser;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.charset.StandardCharsets;
import java.util.Arrays;

import org.junit.jupiter.api.Test;

/** Lecture de bits LSB-first, comme dans les sauvegardes D2. */
class BitReaderTest {

    @Test
    void readsBitsLeastSignificantFirst() {
        // 0b1011_0101 : bits lus dans l'ordre 1,0,1,0,1,1,0,1
        BitReader r = new BitReader(new byte[] {(byte) 0b1011_0101});
        assertTrue(r.readBool());
        assertFalse(r.readBool());
        assertEquals(0b01, r.readBits(2)); // bits 2 et 3 : 1 puis 0 → 0b01
        assertEquals(0b1011, r.readBits(4));
        assertEquals(8, r.bitPosition());
        assertEquals(0, r.bitsRemaining());
    }

    @Test
    void readsValuesAcrossByteBoundaries() {
        BitReader r = new BitReader(new byte[] {(byte) 0xF0, 0x0F});
        r.skipBits(4);
        // bits 4..11 : 1111 (fin du premier octet) puis 1111 (début du second)
        assertEquals(0xFF, r.readBits(8));
        assertEquals(12, r.bitPosition());
        assertEquals(1, r.bytePosition());
    }

    @Test
    void readsLittleEndianIntegers() {
        BitReader r = new BitReader(new byte[] {0x34, 0x12, 0x78, 0x56, 0x34, 0x12, 1, 0, 0, 0, 2, 0, 0, 0});
        assertEquals(0x1234, r.readU16());
        assertEquals(0x12345678L, r.readU32());
        assertEquals(0x0000_0002_0000_0001L, r.readU64());
    }

    @Test
    void readsUnsigned32Bits() {
        BitReader r = new BitReader(new byte[] {(byte) 0xFF, (byte) 0xFF, (byte) 0xFF, (byte) 0xFF});
        assertEquals(0xFFFF_FFFFL, r.readU32());
    }

    @Test
    void peekDoesNotMove() {
        BitReader r = new BitReader(new byte[] {0x2A});
        assertEquals(0x2A, r.peekBits(8));
        assertEquals(0, r.bitPosition());
        assertEquals(0x2A, r.readU8());
    }

    @Test
    void alignsAndSeeks() {
        BitReader r = new BitReader(new byte[4]);
        r.skipBits(3);
        r.alignToByte();
        assertEquals(8, r.bitPosition());
        r.alignToByte();
        assertEquals(8, r.bitPosition());
        r.setBytePosition(3);
        assertEquals(24, r.bitPosition());
        r.setBitPosition(5);
        assertEquals(0, r.bytePosition());
        r.skipBytes(2);
        assertEquals(21, r.bitPosition());
    }

    @Test
    void zeroBitsReadsNothing() {
        BitReader r = new BitReader(new byte[0]);
        assertEquals(0, r.readBits(0));
    }

    @Test
    void rejectsInvalidCountsAndEndOfData() {
        BitReader r = new BitReader(new byte[] {1});
        assertThrows(SaveFormatException.class, () -> r.readBits(33));
        assertThrows(SaveFormatException.class, () -> r.readBits(-1));
        r.readBits(7);
        assertThrows(SaveFormatException.class, () -> r.readBits(2));
        // la position n'a pas bougé après l'échec
        assertEquals(7, r.bitPosition());
    }

    @Test
    void readsFixedStringsUpToTheFirstNul() {
        byte[] data = {'A', 'z', 'u', 'l', 'a', 0, 'x', 'x'};
        assertEquals("Azula", new BitReader(data).readFixedString(8));
        BitReader r = new BitReader("héé".getBytes(StandardCharsets.UTF_8));
        assertEquals("héé", r.readFixedString(5));
    }

    @Test
    void readsNulTerminated8BitStrings() {
        BitReader r = new BitReader(new byte[] {'E', 'l', 'l', 'a', 0, 'Z'});
        assertEquals("Ella", r.read8BitString());
        assertEquals('Z', r.readU8());
    }

    @Test
    void readsNulTerminated7BitStrings() {
        // « Hi » en caractères de 7 bits, LSB-first, puis le nul de fin
        BitWriter w = new BitWriter();
        w.write('H', 7);
        w.write('i', 7);
        w.write(0, 7);
        BitReader r = new BitReader(w.bytes());
        assertEquals("Hi", r.read7BitString());
        assertEquals(21, r.bitPosition());
    }

    @Test
    void readIntReturnsTheBitsAsAnInt() {
        BitReader r = new BitReader(new byte[] {(byte) 0b1010_1101});
        assertEquals(0b101, r.readInt(3));
        assertEquals(0b10101, r.readInt(5));
    }

    @Test
    void lengthIsTheNumberOfBytes() {
        assertEquals(3, new BitReader(new byte[3]).length());
    }

    @Test
    void zeroBitsReadsNothingEvenPastTheEnd() {
        BitReader r = new BitReader(new byte[1]);
        r.skipBits(20);
        assertEquals(0, r.readBits(0));
        assertEquals(20, r.bitPosition());
        assertEquals(0, r.bitsRemaining());
    }

    @Test
    void reads32BitsButNotMore() {
        BitReader r = new BitReader(new byte[] {1, 0, 0, (byte) 0x80, 0});
        assertEquals(0x8000_0001L, r.readBits(32));
        SaveFormatException e = assertThrows(SaveFormatException.class, () -> r.readBits(33));
        assertEquals("Nombre de bits invalide : 33", e.getMessage());
        assertEquals("Nombre de bits invalide : -1", assertThrows(SaveFormatException.class, () -> r.readBits(-1)).getMessage());
    }

    @Test
    void reportsTheBitPositionAtTheEndOfData() {
        BitReader r = new BitReader(new byte[] {1});
        r.skipBits(3);
        SaveFormatException e = assertThrows(SaveFormatException.class, () -> r.readBits(6));
        assertEquals("Fin de fichier inattendue (bit 3)", e.getMessage());
        // exactement les bits restants : pas d'erreur
        assertEquals(0, r.readBits(5));
    }

    @Test
    void cuts8BitStringsAfter64Characters() {
        // 70 caractères sans nul : la lecture s'arrête au 64e, le suivant reste à lire
        byte[] data = new byte[70];
        Arrays.fill(data, (byte) 'a');
        data[64] = 'b';
        BitReader r = new BitReader(data);
        assertEquals("a".repeat(64), r.read8BitString());
        assertEquals(64, r.bytePosition());
        assertEquals('b', r.readU8());
    }

    @Test
    void cuts7BitStringsAfter32Characters() {
        BitWriter w = new BitWriter();
        for (int i = 0; i < 32; i++) {
            w.write('k', 7);
        }
        w.write('z', 7);
        BitReader r = new BitReader(w.bytes());
        assertEquals("k".repeat(32), r.read7BitString());
        assertEquals(32 * 7, r.bitPosition());
        assertEquals('z', r.readBits(7));
    }

    /** Écriture LSB-first, pour fabriquer des données de test. */
    static final class BitWriter {
        private final java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
        private int current;
        private int used;

        /** écrit {@code count} bits de {@code value}, bit de poids faible d'abord */
        BitWriter write(long value, int count) {
            for (int i = 0; i < count; i++) {
                bit((int) ((value >>> i) & 1));
            }
            return this;
        }

        /** écrit un code Huffman, bit de poids fort d'abord (comme le jeu) */
        BitWriter writeMsbFirst(int code, int length) {
            for (int i = length - 1; i >= 0; i--) {
                bit((code >>> i) & 1);
            }
            return this;
        }

        private void bit(int b) {
            current |= b << used;
            if (++used == 8) {
                out.write(current);
                current = 0;
                used = 0;
            }
        }

        byte[] bytes() {
            if (used > 0) {
                out.write(current);
                current = 0;
                used = 0;
            }
            return out.toByteArray();
        }
    }
}
