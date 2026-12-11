//! Test bit writer, used to build data to read.

/// Huffman table of the item codes, copied separately from the decoder's: symbol, code
/// (most significant bit first), length.
pub(crate) const HUFFMAN_CODES: [(char, u32, u32); 37] = [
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

/// Writes bits one after another, into bytes filled least significant bit first.
#[derive(Default)]
pub(crate) struct BitWriter {
    pub bytes: Vec<u8>,
    used: u32,
}

impl BitWriter {
    /// Writes the `count` least significant bits of `value`, least significant bit first.
    pub(crate) fn write(mut self, value: u64, count: u32) -> BitWriter {
        for i in 0..count {
            self = self.bit((value >> i) & 1 != 0);
        }
        self
    }

    /// Writes a Huffman code of `length` bits, most significant bit first (like the game).
    pub(crate) fn write_msb_first(mut self, code: u32, length: u32) -> BitWriter {
        for i in (0..length).rev() {
            self = self.bit((code >> i) & 1 != 0);
        }
        self
    }

    /// Writes the text as Huffman codes, as is (without padding to 4 characters).
    pub(crate) fn write_code(self, text: &str) -> BitWriter {
        text.chars().fold(self, |writer, symbol| {
            let &(_, code, length) = HUFFMAN_CODES.iter().find(|(s, _, _)| *s == symbol).unwrap();
            writer.write_msb_first(code, length)
        })
    }

    /// Writes a UTF-8 string as bytes, followed by a null.
    pub(crate) fn write_8bit_string(self, text: &str) -> BitWriter {
        text.bytes()
            .chain([0])
            .fold(self, |writer, byte| writer.write(u64::from(byte), 8))
    }

    /// Writes an ASCII string as 7-bit characters, followed by a null.
    pub(crate) fn write_7bit_string(self, text: &str) -> BitWriter {
        text.bytes()
            .chain([0])
            .fold(self, |writer, byte| writer.write(u64::from(byte), 7))
    }

    /// Writes bytes as they are.
    pub(crate) fn write_bytes(self, bytes: &[u8]) -> BitWriter {
        bytes
            .iter()
            .fold(self, |writer, &byte| writer.write(u64::from(byte), 8))
    }

    /// Writes a UTF-8 string in a field of `size` bytes, padded with nulls.
    pub(crate) fn write_fixed_string(self, text: &str, size: usize) -> BitWriter {
        let mut field = text.as_bytes().to_vec();
        field.resize(size, 0);
        self.write_bytes(&field)
    }

    fn bit(mut self, bit: bool) -> BitWriter {
        if self.used == 0 {
            self.bytes.push(0);
        }
        *self.bytes.last_mut().unwrap() |= u8::from(bit) << self.used;
        self.used = (self.used + 1) % 8;
        self
    }
}
