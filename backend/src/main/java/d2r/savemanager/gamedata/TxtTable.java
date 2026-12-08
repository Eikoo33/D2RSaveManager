package d2r.savemanager.gamedata;

import java.io.IOException;
import java.io.InputStream;
import java.io.UncheckedIOException;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Table tabulée (.txt) du jeu : une ligne d'en-tête puis une ligne par enregistrement.
 */
public final class TxtTable {

    private final Map<String, Integer> columns = new HashMap<>();
    private final List<String[]> rows = new ArrayList<>();

    private TxtTable() {
    }

    public static TxtTable load(String resource) {
        InputStream in = TxtTable.class.getResourceAsStream(resource);
        if (in == null) {
            throw new IllegalStateException("Ressource introuvable : " + resource);
        }
        return read(in);
    }

    /** Lit une table depuis un flux, qui est fermé ensuite. */
    static TxtTable read(InputStream source) {
        String content;
        try (InputStream in = source) {
            content = new String(in.readAllBytes(), StandardCharsets.UTF_8);
        } catch (IOException e) {
            throw new UncheckedIOException(e);
        }
        if (content.startsWith("\uFEFF")) {
            content = content.substring(1);
        }
        TxtTable table = new TxtTable();
        String[] lines = content.split("\n");
        String[] header = lines[0].replace("\r", "").split("\t", -1);
        for (int i = 0; i < header.length; i++) {
            String name = header[i].trim().toLowerCase(Locale.ROOT);
            if (!name.isEmpty()) {
                table.columns.putIfAbsent(name, i);
            }
        }
        for (int i = 1; i < lines.length; i++) {
            String line = lines[i].replace("\r", "");
            if (line.isBlank()) {
                continue;
            }
            table.rows.add(line.split("\t", -1));
        }
        return table;
    }

    public int size() {
        return rows.size();
    }

    public boolean hasColumn(String column) {
        return columns.containsKey(column.toLowerCase(Locale.ROOT));
    }

    public String get(int row, String column) {
        Integer idx = columns.get(column.toLowerCase(Locale.ROOT));
        if (idx == null || row < 0 || row >= rows.size()) {
            return "";
        }
        String[] r = rows.get(row);
        return idx < r.length ? r[idx].trim() : "";
    }

    public int getInt(int row, String column) {
        return parseInt(get(row, column), 0);
    }

    public int getInt(int row, String column, int defaultValue) {
        return parseInt(get(row, column), defaultValue);
    }

    public boolean getBool(int row, String column) {
        String v = get(row, column);
        return "1".equals(v) || "true".equalsIgnoreCase(v);
    }

    static int parseInt(String value, int defaultValue) {
        if (value == null || value.isEmpty()) {
            return defaultValue;
        }
        try {
            return Integer.parseInt(value);
        } catch (NumberFormatException e) {
            return defaultValue;
        }
    }
}
