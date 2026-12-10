//! Tab-separated (`.txt`) game table: a header line, then one line per record.

use std::collections::HashMap;
use std::str::FromStr;

/// Tab-separated table read from the text of a game `.txt` file.
pub struct TxtTable {
    columns: HashMap<String, usize>,
    rows: Vec<Vec<String>>,
}

impl TxtTable {
    /// Reads a table: BOM and `\r` removed, case-insensitive header, blank lines ignored.
    pub fn parse(content: &str) -> TxtTable {
        let content = content.strip_prefix('\u{FEFF}').unwrap_or(content);
        let mut lines = content.split('\n').map(|line| line.replace('\r', ""));
        let mut columns = HashMap::new();
        let header = lines.next().unwrap_or_default();
        for (index, name) in header.split('\t').enumerate() {
            let name = trim(name).to_lowercase();
            if !name.is_empty() {
                columns.entry(name).or_insert(index);
            }
        }
        let rows = lines
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.split('\t').map(str::to_owned).collect())
            .collect();
        TxtTable { columns, rows }
    }

    /// Number of records (non-blank lines after the header).
    pub fn size(&self) -> usize {
        self.rows.len()
    }

    /// True if the header names this column (case-insensitive).
    pub fn has_column(&self, column: &str) -> bool {
        self.columns.contains_key(&column.to_lowercase())
    }

    /// Trimmed cell; `""` if the column is unknown, the row out of bounds or the cell
    /// missing.
    pub fn get(&self, row: usize, column: &str) -> &str {
        self.columns
            .get(&column.to_lowercase())
            .and_then(|&index| self.rows.get(row)?.get(index))
            .map_or("", |cell| trim(cell))
    }

    /// Cell read as an integer, 0 if it is empty or not numeric.
    pub fn get_int(&self, row: usize, column: &str) -> i32 {
        self.get_int_or(row, column, 0)
    }

    /// Cell read as an integer, `default` if it is empty or not numeric.
    pub fn get_int_or(&self, row: usize, column: &str, default: i32) -> i32 {
        self.get(row, column).parse().unwrap_or(default)
    }

    /// Cell read as a number of type `T`, 0 (its default) if it is empty, not numeric or
    /// outside `T` (a negative cell for an unsigned `T`).
    pub fn get_number<T: FromStr + Default>(&self, row: usize, column: &str) -> T {
        self.get(row, column).parse().unwrap_or_default()
    }

    /// True if the cell is `1` or `true` (case-insensitive).
    pub fn get_bool(&self, row: usize, column: &str) -> bool {
        let value = self.get(row, column);
        value == "1" || value.eq_ignore_ascii_case("true")
    }
}

/// Strips the characters up to space (U+0020) at both ends: control characters go, the
/// non-breaking space stays (the game tables are read so).
pub fn trim(text: &str) -> &str {
    text.trim_matches(|c| c <= ' ')
}

#[cfg(test)]
mod tests {
    use super::TxtTable;

    /// Same content as `testdata/table.txt` on the Java side: BOM, CRLF line endings,
    /// unnamed column, duplicate `Code` column, empty line, short line without a final `\r`.
    const TABLE: &str = "\u{FEFF}Name\tCode\tLevel\t\tSpawnable\tCode\r\n\
                         Ber Rune\tr30\t63\t\t1\tdouble\r\n\
                         \r\n\
                         Shako\tuap \t\t\ttrue\r\n\
                         Court\tx\tabc";

    #[test]
    fn ignores_blank_lines() {
        let table = TxtTable::parse(TABLE);
        assert_eq!(table.size(), 3);
        assert_eq!(TxtTable::parse("Nom\n  \t \n\nA\n").size(), 1);
    }

    #[test]
    fn reads_columns_case_insensitively() {
        let table = TxtTable::parse(TABLE);
        assert_eq!(table.get(0, "name"), "Ber Rune");
        assert_eq!(table.get(0, "NAME"), "Ber Rune");
        assert!(table.has_column("level"));
        assert!(table.has_column("LEVEL"));
        assert!(!table.has_column("absent"));
        assert!(!table.has_column(""));
    }

    #[test]
    fn strips_the_bom_and_carriage_returns() {
        let table = TxtTable::parse(TABLE);
        assert!(table.has_column("name"));
        assert_eq!(table.get(0, "code"), "r30");
        // the last cell of a CRLF line does not keep the \r
        assert_eq!(table.get(1, "spawnable"), "true");
    }

    #[test]
    fn trims_column_names() {
        let table = TxtTable::parse(" Nom \tValeur\nA\t1\n");
        assert_eq!(table.get(0, "nom"), "A");
    }

    #[test]
    fn trims_characters_up_to_space() {
        // the characters <= U+0020 are stripped (control characters included), but not the
        // non-breaking space U+00A0 nor U+0085, which str::trim() would strip.
        let table = TxtTable::parse("\u{1}Nom\u{1F}\tAutre\n\u{A0}A\u{85}\t\u{1}x\u{B}\n");
        assert_eq!(table.get(0, "nom"), "\u{A0}A\u{85}");
        assert_eq!(table.get(0, "autre"), "x");
        let table = TxtTable::parse("\u{A0}Nom\nA\n");
        assert!(!table.has_column("nom"));
        assert!(table.has_column("\u{A0}nom"));
    }

    #[test]
    fn keeps_the_first_duplicate_column_and_trims_values() {
        let table = TxtTable::parse(TABLE);
        assert_eq!(table.get(0, "code"), "r30");
        assert_eq!(table.get(1, "code"), "uap");
    }

    #[test]
    fn returns_an_empty_string_for_a_missing_cell() {
        let table = TxtTable::parse(TABLE);
        // cell missing from the short line, row out of bounds, unknown column
        assert_eq!(table.get(2, "spawnable"), "");
        assert_eq!(table.get(3, "name"), "");
        assert_eq!(table.get(99, "name"), "");
        assert_eq!(table.get(0, "absent"), "");
    }

    #[test]
    fn reads_an_integer_defaulting_to_zero() {
        let table = TxtTable::parse(TABLE);
        assert_eq!(table.get_int(0, "level"), 63);
        assert_eq!(table.get_int(1, "level"), 0);
        assert_eq!(table.get_int(2, "level"), 0);
    }

    #[test]
    fn reads_a_number_of_the_type_asked_defaulting_to_zero() {
        let table = TxtTable::parse("A\tB\tC\tD\n12\t-3\t1.5\t256\n");
        assert_eq!(table.get_number::<u32>(0, "a"), 12);
        assert_eq!(table.get_number::<i32>(0, "b"), -3);
        // negative for an unsigned type, not numeric, outside the type, missing
        assert_eq!(table.get_number::<u32>(0, "b"), 0);
        assert_eq!(table.get_number::<u32>(0, "c"), 0);
        assert_eq!(table.get_number::<u8>(0, "d"), 0);
        assert_eq!(table.get_number::<u32>(0, "absent"), 0);
    }

    #[test]
    fn reads_an_integer_with_a_chosen_default() {
        let table = TxtTable::parse("A\tB\tC\tD\n12\t-3\t1.5\t99999999999\n");
        assert_eq!(table.get_int_or(0, "a", 5), 12);
        assert_eq!(table.get_int_or(0, "b", 5), -3);
        assert_eq!(TxtTable::parse("A\n+5\n").get_int_or(0, "a", 0), 5);
        // not numeric, outside 32-bit integers, empty, missing
        assert_eq!(table.get_int_or(0, "c", 5), 5);
        assert_eq!(table.get_int_or(0, "d", 5), 5);
        let table = TxtTable::parse(TABLE);
        assert_eq!(table.get_int_or(1, "level", -1), -1);
        assert_eq!(table.get_int_or(2, "level", 7), 7);
        assert_eq!(table.get_int_or(0, "absent", 7), 7);
    }

    #[test]
    fn reads_a_boolean() {
        let table = TxtTable::parse(TABLE);
        assert!(table.get_bool(0, "Spawnable"));
        assert!(table.get_bool(1, "spawnable"));
        assert!(!table.get_bool(2, "spawnable"));
        let table = TxtTable::parse("A\tB\tC\tD\nTRUE\t0\toui\t\n");
        assert!(table.get_bool(0, "a"));
        assert!(!table.get_bool(0, "b"));
        assert!(!table.get_bool(0, "c"));
        assert!(!table.get_bool(0, "d"));
    }
}
