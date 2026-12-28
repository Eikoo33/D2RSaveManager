//! Huffman decoding of item codes (D2R saves, version above 96).

use crate::bit_reader::BitReader;
use crate::error::ReadError;

/// Length of the longest code.
const MAX_LENGTH: u32 = 9;

/// The game's table: symbol, code (most significant bit first), length.
const CODES: [(char, u32, u32); 37] = [
    ('0', 0b11111011, 8),
    (' ', 0b10, 2),
    ('1', 0b1111100, 7),
    ('2', 0b001100, 6),
    ('3', 0b1101101, 7),
    ('4', 0b11111010, 8),
    ('5', 0b00010110, 8),
    ('6', 0b1101111, 7),
    ('7', 0b01111, 5),
    ('8', 0b000100, 6),
    ('9', 0b01110, 5),
    ('a', 0b11110, 5),
    ('b', 0b0101, 4),
    ('c', 0b01000, 5),
    ('d', 0b110001, 6),
    ('e', 0b110000, 6),
    ('f', 0b010011, 6),
    ('g', 0b11010, 5),
    ('h', 0b00011, 5),
    ('i', 0b1111110, 7),
    ('j', 0b000101110, 9),
    ('k', 0b010010, 6),
    ('l', 0b11101, 5),
    ('m', 0b01101, 5),
    ('n', 0b001101, 6),
    ('o', 0b1111111, 7),
    ('p', 0b11001, 5),
    ('q', 0b11011001, 8),
    ('r', 0b11100, 5),
    ('s', 0b0010, 4),
    ('t', 0b01100, 5),
    ('u', 0b00001, 5),
    ('v', 0b1101110, 7),
    ('w', 0b00000, 5),
    ('x', 0b00111, 5),
    ('y', 0b0001010, 7),
    ('z', 0b11011000, 8),
];

/// Decoding table, indexed by the next 9 bits of the stream (the first one read as the
/// least significant bit): symbol and length of the code they start with, length 0 if none.
struct DecodingTable {
    symbols: [char; 1 << MAX_LENGTH],
    lengths: [u32; 1 << MAX_LENGTH],
}

const TABLE: DecodingTable = build_table();

/// Fills, for each code, every slot whose first stream bits are that code.
const fn build_table() -> DecodingTable {
    let mut table = DecodingTable {
        symbols: ['\0'; 1 << MAX_LENGTH],
        lengths: [0; 1 << MAX_LENGTH],
    };
    let mut i = 0;
    while i < CODES.len() {
        let (symbol, code, length) = CODES[i];
        // the stream delivers the code's most significant bit first: it lands as the least
        // significant one
        let stream = code.reverse_bits() >> (32 - length);
        let mut suffix = 0;
        while suffix < 1 << (MAX_LENGTH - length) {
            // `+` rather than `|`: the bits do not overlap, and `^` would be an equivalent
            // mutant
            let index = (stream + (suffix << length)) as usize;
            table.symbols[index] = symbol;
            table.lengths[index] = length;
            suffix += 1;
        }
        i += 1;
    }
    table
}

/// Reads an item code: 4 Huffman symbols. The string is returned raw, spaces included
/// (`"r30 "`); stripping them is the caller's job.
pub fn read_item_code(reader: &mut BitReader<'_>) -> Result<String, ReadError> {
    let mut code = String::with_capacity(4);
    for _ in 0..4 {
        // past `u32::MAX` remaining bits, there are more than enough
        let available = u32::try_from(reader.bits_remaining())
            .unwrap_or(MAX_LENGTH)
            .min(MAX_LENGTH);
        // cannot fail: at most 9 bits, and no more than the remaining bits
        let pattern = reader
            .peek_bits(available)
            .expect("peek limited to the remaining bits") as usize;
        let length = TABLE.lengths[pattern];
        if length == 0 || length > available {
            return Err(ReadError::InvalidHuffmanCode);
        }
        reader.skip_bits(u64::from(length));
        code.push(TABLE.symbols[pattern]);
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{TABLE, build_table, read_item_code};
    use crate::bit_reader::BitReader;
    use crate::bit_writer::{BitWriter, HUFFMAN_CODES};
    use crate::error::ReadError;

    #[tag(unit)]
    #[test]
    fn table_computed_at_run_time_matches_the_compile_time_one() {
        // `TABLE` is evaluated by the compiler, which coverage measurement does not see:
        // this test also runs `build_table` at test time.
        let table = build_table();
        assert_eq!(table.symbols, TABLE.symbols);
        assert_eq!(table.lengths, TABLE.lengths);
    }

    #[tag(unit)]
    #[test]
    fn reads_two_item_codes_in_a_row_spaces_included() {
        let data = BitWriter::default().write_code("r30 uap ").bytes;
        let mut reader = BitReader::new(&data);
        assert_eq!(read_item_code(&mut reader), Ok("r30 ".to_owned()));
        assert_eq!(read_item_code(&mut reader), Ok("uap ".to_owned()));
        // 5 + 7 + 8 + 2 then 5 + 5 + 5 + 2 bits
        assert_eq!(reader.bit_position(), 39);
    }

    #[tag(unit)]
    #[test]
    fn reads_each_of_the_37_symbols() {
        for (symbol, _, length) in HUFFMAN_CODES {
            let text = symbol.to_string().repeat(4);
            let data = BitWriter::default().write_code(&text).bytes;
            let mut reader = BitReader::new(&data);
            assert_eq!(read_item_code(&mut reader), Ok(text), "symbol {symbol:?}");
            assert_eq!(reader.bit_position(), u64::from(4 * length));
        }
    }

    #[tag(unit)]
    #[test]
    fn only_one_9_bit_pattern_starts_no_code() {
        // the table covers 511 of the 512 9-bit patterns; the zeros after the pattern read as
        // « w » and cannot form the refused pattern, which ends with a 1
        let refused: Vec<u32> = (0..512)
            .filter(|&pattern| {
                let data = BitWriter::default()
                    .write_msb_first(pattern, 9)
                    .write(0, 36)
                    .bytes;
                read_item_code(&mut BitReader::new(&data)).is_err()
            })
            .collect();
        assert_eq!(refused, vec![0b000101111]);
    }

    #[tag(unit)]
    #[test]
    fn refuses_the_pattern_without_a_symbol() {
        let data = BitWriter::default()
            .write_msb_first(0b000101111, 9)
            .write_code("r30")
            .bytes;
        assert_eq!(
            read_item_code(&mut BitReader::new(&data)),
            Err(ReadError::InvalidHuffmanCode)
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_a_code_running_past_the_end_of_data() {
        // « r3 » takes 12 bits: the 4 padding bits (0000) start the code of « w », which needs
        // 5
        let data = BitWriter::default().write_code("r3").bytes;
        assert_eq!(
            read_item_code(&mut BitReader::new(&data)),
            Err(ReadError::InvalidHuffmanCode)
        );
        assert_eq!(
            read_item_code(&mut BitReader::new(&[])),
            Err(ReadError::InvalidHuffmanCode)
        );
    }
}
