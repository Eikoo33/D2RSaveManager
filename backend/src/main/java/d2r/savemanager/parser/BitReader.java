package d2r.savemanager.parser;

import java.nio.charset.StandardCharsets;

/**
 * Lecteur de bits LSB-first (ordre utilisé par toutes les structures des sauvegardes D2).
 */
public final class BitReader {

    private final byte[] data;
    private long pos;

    public BitReader(byte[] data) {
        this.data = data;
    }

    public long bitPosition() {
        return pos;
    }

    public int bytePosition() {
        return (int) (pos >>> 3);
    }

    public void setBytePosition(int byteOffset) {
        pos = ((long) byteOffset) << 3;
    }

    public void setBitPosition(long bit) {
        pos = bit;
    }

    public long bitsRemaining() {
        return Math.max(0, ((long) data.length << 3) - pos);
    }

    public int length() {
        return data.length;
    }

    /** Lit jusqu'à 32 bits non signés. */
    public long readBits(int count) {
        if (count < 0 || count > 32) {
            throw new SaveFormatException("Nombre de bits invalide : " + count);
        }
        // bitsRemaining() vaut 0 au-delà de la fin : lire 0 bit y reste possible et renvoie 0
        if (count > bitsRemaining()) {
            throw new SaveFormatException("Fin de fichier inattendue (bit " + pos + ")");
        }
        long result = 0;
        for (int i = 0; i < count; i++) {
            long p = pos + i;
            int bit = (data[(int) (p >>> 3)] >> (int) (p & 7)) & 1;
            result |= ((long) bit) << i;
        }
        pos += count;
        return result;
    }

    public int readInt(int count) {
        return (int) readBits(count);
    }

    public long peekBits(int count) {
        long saved = pos;
        try {
            return readBits(count);
        } finally {
            pos = saved;
        }
    }

    public boolean readBool() {
        return readBits(1) != 0;
    }

    public int readU8() {
        return (int) readBits(8);
    }

    public int readU16() {
        return (int) readBits(16);
    }

    public long readU32() {
        return readBits(32);
    }

    public long readU64() {
        long low = readU32();
        long high = readU32();
        return low | (high << 32);
    }

    public void skipBits(long count) {
        pos += count;
    }

    public void skipBytes(int count) {
        pos += (long) count << 3;
    }

    public void alignToByte() {
        pos = (pos + 7) & ~7L;
    }

    /** Chaîne UTF-8 de taille fixe, coupée au premier octet nul. */
    public String readFixedString(int length) {
        byte[] buf = new byte[length];
        for (int i = 0; i < length; i++) {
            buf[i] = (byte) readU8();
        }
        int end = 0;
        while (end < length && buf[end] != 0) {
            end++;
        }
        return new String(buf, 0, end, StandardCharsets.UTF_8);
    }

    /** Chaîne terminée par un nul, caractères de 8 bits (D2R &gt; v97). */
    public String read8BitString() {
        byte[] buf = new byte[64];
        int len = 0;
        while (len < buf.length) {
            int ch = readU8();
            if (ch == 0) {
                break;
            }
            buf[len++] = (byte) ch;
        }
        return new String(buf, 0, len, StandardCharsets.UTF_8);
    }

    /** Chaîne terminée par un nul, caractères de 7 bits (anciens formats). */
    public String read7BitString() {
        StringBuilder sb = new StringBuilder();
        while (sb.length() < 32) {
            int ch = (int) readBits(7);
            if (ch == 0) {
                break;
            }
            sb.append((char) ch);
        }
        return sb.toString();
    }
}
