package d2r.savemanager.parser;

/**
 * Décodage Huffman des codes d'objets (D2R, version de sauvegarde &gt; 96).
 */
final class Huffman {

    private static final int MAX_CODE_LENGTH = 9;

    /** symbole, code (MSB en premier), longueur. */
    private static final Object[][] TABLE = {
            {'0', 0b11111011, 8}, {' ', 0b10, 2}, {'1', 0b1111100, 7}, {'2', 0b001100, 6},
            {'3', 0b1101101, 7}, {'4', 0b11111010, 8}, {'5', 0b00010110, 8}, {'6', 0b1101111, 7},
            {'7', 0b01111, 5}, {'8', 0b000100, 6}, {'9', 0b01110, 5}, {'a', 0b11110, 5},
            {'b', 0b0101, 4}, {'c', 0b01000, 5}, {'d', 0b110001, 6}, {'e', 0b110000, 6},
            {'f', 0b010011, 6}, {'g', 0b11010, 5}, {'h', 0b00011, 5}, {'i', 0b1111110, 7},
            {'j', 0b000101110, 9}, {'k', 0b010010, 6}, {'l', 0b11101, 5}, {'m', 0b01101, 5},
            {'n', 0b001101, 6}, {'o', 0b1111111, 7}, {'p', 0b11001, 5}, {'q', 0b11011001, 8},
            {'r', 0b11100, 5}, {'s', 0b0010, 4}, {'t', 0b01100, 5}, {'u', 0b00001, 5},
            {'v', 0b1101110, 7}, {'w', 0b00000, 5}, {'x', 0b00111, 5}, {'y', 0b0001010, 7},
            {'z', 0b11011000, 8},
    };

    private static final char[] DECODE_SYMBOL = new char[1 << MAX_CODE_LENGTH];
    private static final int[] DECODE_LENGTH = new int[1 << MAX_CODE_LENGTH];

    static {
        for (Object[] entry : TABLE) {
            char sym = (Character) entry[0];
            int bits = (Integer) entry[1];
            int len = (Integer) entry[2];
            int stream = reverse(bits, len);
            for (int fill = 0; fill < (1 << (MAX_CODE_LENGTH - len)); fill++) {
                int idx = stream | (fill << len);
                DECODE_SYMBOL[idx] = sym;
                DECODE_LENGTH[idx] = len;
            }
        }
    }

    private Huffman() {
    }

    private static int reverse(int value, int length) {
        int result = 0;
        for (int i = 0; i < length; i++) {
            result = (result << 1) | (value & 1);
            value >>= 1;
        }
        return result;
    }

    /** Décode un code d'objet (4 caractères). */
    static String decode(BitReader r) {
        StringBuilder sb = new StringBuilder(4);
        for (int i = 0; i < 4; i++) {
            int available = (int) Math.min(r.bitsRemaining(), MAX_CODE_LENGTH);
            int peek = (int) r.peekBits(available);
            int len = DECODE_LENGTH[peek];
            if (len == 0 || len > available) {
                throw new SaveFormatException("Code Huffman invalide");
            }
            r.skipBits(len);
            sb.append(DECODE_SYMBOL[peek]);
        }
        return sb.toString();
    }
}
