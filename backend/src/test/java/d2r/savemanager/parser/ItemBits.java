package d2r.savemanager.parser;

import java.io.ByteArrayOutputStream;
import java.nio.charset.StandardCharsets;

import d2r.savemanager.parser.BitReaderTest.BitWriter;

/**
 * Fabrique, champ par champ et dans l'ordre du format, les bits d'un objet de sauvegarde.
 * Chaque méthode écrit exactement ce qu'elle nomme : c'est au test de choisir les champs que le parseur attend.
 */
final class ItemBits {

    /** table Huffman des codes d'objets : symbole, code (bit de poids fort d'abord), longueur */
    private static final Object[][] HUFFMAN = {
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

    private final BitWriter w = new BitWriter();

    ItemBits bits(long value, int count) {
        w.write(value, count);
        return this;
    }

    ItemBits bool(boolean value) {
        return bits(value ? 1 : 0, 1);
    }

    /** marqueur « JM » des anciens formats (version &lt;= 96) */
    ItemBits jm() {
        return bits(0x4D4A, 16);
    }

    ItemBits flags(int flags) {
        return bits(flags & 0xFFFFFFFFL, 32);
    }

    /** version de format de l'objet sur 3 bits (sauvegardes &gt; 96) */
    ItemBits format3(int value) {
        return bits(value, 3);
    }

    /** version de format de l'objet sur 10 bits (sauvegardes &lt;= 96) */
    ItemBits format10(int value) {
        return bits(value, 10);
    }

    /** objet rangé : mode, emplacement porté, colonne, ligne, page de rangement (-1 aucune) */
    ItemBits stored(int mode, int bodyLocation, int x, int y, int storePage) {
        return bits(mode, 3).bits(bodyLocation, 4).bits(x, 4).bits(y, 4).bits(storePage + 1, 3);
    }

    /** objet au sol (mode 3) : coordonnées sur 16 bits */
    ItemBits onGround(int x, int y) {
        return bits(3, 3).bits(x, 16).bits(y, 16);
    }

    /** code d'objet compressé (Huffman), complété par des espaces jusqu'à 4 caractères */
    ItemBits code(String code) {
        String padded = (code + "    ").substring(0, 4);
        for (char c : padded.toCharArray()) {
            Object[] entry = huffman(c);
            w.writeMsbFirst((Integer) entry[1], (Integer) entry[2]);
        }
        return this;
    }

    /** code d'objet en 4 octets ASCII (sauvegardes &lt;= 96) */
    ItemBits asciiCode(String code) {
        for (char c : (code + "    ").substring(0, 4).toCharArray()) {
            bits(c, 8);
        }
        return this;
    }

    /** chaîne de caractères de 8 bits terminée par un nul */
    ItemBits string8(String text) {
        for (byte b : text.getBytes(StandardCharsets.UTF_8)) {
            bits(b & 0xFF, 8);
        }
        return bits(0, 8);
    }

    /** chaîne de caractères de 7 bits terminée par un nul */
    ItemBits string7(String text) {
        for (char c : text.toCharArray()) {
            bits(c, 7);
        }
        return bits(0, 7);
    }

    /** fin de liste de statistiques (identifiant 511) */
    ItemBits endStats() {
        return bits(511, 9);
    }

    /** octets de l'objet, complétés jusqu'à l'octet */
    byte[] bytes() {
        return w.bytes();
    }

    private static Object[] huffman(char c) {
        for (Object[] entry : HUFFMAN) {
            if ((Character) entry[0] == c) {
                return entry;
            }
        }
        throw new IllegalArgumentException("symbole sans code Huffman : " + c);
    }

    /** liste « JM » + nombre + objets (chacun déjà aligné sur l'octet) */
    static byte[] list(byte[]... items) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        out.write('J');
        out.write('M');
        out.write(items.length & 0xFF);
        out.write(items.length >> 8);
        for (byte[] item : items) {
            out.writeBytes(item);
        }
        return out.toByteArray();
    }

    /** concatène des blocs d'octets */
    static byte[] concat(byte[]... parts) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        for (byte[] part : parts) {
            out.writeBytes(part);
        }
        return out.toByteArray();
    }
}
