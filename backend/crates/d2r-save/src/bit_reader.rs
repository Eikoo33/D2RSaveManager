//! Bit reader, least significant bit first (the order of every structure in Diablo II
//! saves).

use crate::error::ReadError;

/// Bit reader over in-memory bytes.
pub struct BitReader<'a> {
    data: &'a [u8],
    position: u64,
}

impl<'a> BitReader<'a> {
    /// Reader positioned at the start of the data.
    pub fn new(data: &'a [u8]) -> BitReader<'a> {
        BitReader { data, position: 0 }
    }

    /// Read position, in bits.
    pub fn bit_position(&self) -> u64 {
        self.position
    }

    /// Read position, in whole bytes (the bits of a started byte do not count).
    pub fn byte_position(&self) -> usize {
        (self.position / 8) as usize
    }

    /// Moves the read position to the start of the given byte.
    pub fn set_byte_position(&mut self, byte: usize) {
        self.position = byte as u64 * 8;
    }

    /// Bits left to read; 0 past the end.
    pub fn bits_remaining(&self) -> u64 {
        (self.data.len() as u64 * 8).saturating_sub(self.position)
    }

    /// Reads `count` bits (32 at most), least significant bit first; reading 0 bits returns
    /// 0, even past the end. On error, the position does not move.
    pub fn read_bits(&mut self, count: u32) -> Result<u32, ReadError> {
        if count > 32 {
            return Err(ReadError::InvalidBitCount { count });
        }
        if u64::from(count) > self.bits_remaining() {
            return Err(ReadError::EndOfFile { bit: self.position });
        }
        let mut value = 0;
        for i in 0..count {
            let bit = self.position + u64::from(i);
            let byte = u32::from(self.data[(bit / 8) as usize]);
            // `+` rather than `|`: the bits do not overlap, and `^` would be an equivalent
            // mutant.
            value += ((byte >> (bit % 8)) & 1) << i;
        }
        self.position += u64::from(count);
        Ok(value)
    }

    /// Like [`read_bits`](Self::read_bits), without moving forward.
    pub fn peek_bits(&mut self, count: u32) -> Result<u32, ReadError> {
        let position = self.position;
        let value = self.read_bits(count);
        self.position = position;
        value
    }

    /// Reads one bit.
    pub fn read_bool(&mut self) -> Result<bool, ReadError> {
        self.read_bits(1).map(|bit| bit != 0)
    }

    /// Reads `COUNT` bits (8 at most, checked at compile time) as a `u8`.
    pub fn read_bits_u8<const COUNT: u32>(&mut self) -> Result<u8, ReadError> {
        const { assert!(COUNT <= 8) };
        // at most 8 bits read: the value is whole in its least significant byte
        let [low, ..] = self.read_bits(COUNT)?.to_le_bytes();
        Ok(low)
    }

    /// Reads `COUNT` bits (16 at most, checked at compile time) as a `u16`.
    pub fn read_bits_u16<const COUNT: u32>(&mut self) -> Result<u16, ReadError> {
        const { assert!(COUNT <= 16) };
        // at most 16 bits read: the value is whole in its two least significant bytes
        let [low, high, ..] = self.read_bits(COUNT)?.to_le_bytes();
        Ok(u16::from_le_bytes([low, high]))
    }

    /// Reads 8 bits.
    pub fn read_u8(&mut self) -> Result<u8, ReadError> {
        self.read_bits_u8::<8>()
    }

    /// Reads 16 bits.
    pub fn read_u16(&mut self) -> Result<u16, ReadError> {
        self.read_bits_u16::<16>()
    }

    /// Reads 32 bits.
    pub fn read_u32(&mut self) -> Result<u32, ReadError> {
        self.read_bits(32)
    }

    /// Reads 64 bits: the 32 least significant bits, then the 32 most significant.
    pub fn read_u64(&mut self) -> Result<u64, ReadError> {
        let low = self.read_u32()?;
        let high = self.read_u32()?;
        // `+` rather than `|`, for the same reason as in `read_bits`
        Ok((u64::from(high) << 32) + u64::from(low))
    }

    /// Moves forward `count` bits, unchecked.
    pub fn skip_bits(&mut self, count: u64) {
        self.position += count;
    }

    /// Moves forward `count` bytes, unchecked.
    pub fn skip_bytes(&mut self, count: usize) {
        self.position += count as u64 * 8;
    }

    /// Moves forward to the start of the next byte, unless already there.
    pub fn align_to_byte(&mut self) {
        self.position = self.position.next_multiple_of(8);
    }

    /// UTF-8 string of `length` bytes, cut at the first null byte; an invalid sequence
    /// becomes U+FFFD.
    pub fn read_fixed_string(&mut self, length: usize) -> Result<String, ReadError> {
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            bytes.push(self.read_u8()?);
        }
        let end = bytes.iter().position(|&byte| byte == 0).unwrap_or(length);
        Ok(utf8(&bytes[..end]))
    }

    /// Null-terminated UTF-8 string of at most 64 bytes (D2R saves after v97).
    pub fn read_8bit_string(&mut self) -> Result<String, ReadError> {
        let mut bytes = Vec::new();
        while bytes.len() < 64 {
            let byte = self.read_u8()?;
            if byte == 0 {
                break;
            }
            bytes.push(byte);
        }
        Ok(utf8(&bytes))
    }

    /// Null-terminated string of 7-bit characters, of at most 32 characters (old formats).
    pub fn read_7bit_string(&mut self) -> Result<String, ReadError> {
        let mut string = String::new();
        while string.len() < 32 {
            let character = self.read_bits_u8::<7>()?;
            if character == 0 {
                break;
            }
            string.push(char::from(character));
        }
        Ok(string)
    }
}

/// Decodes UTF-8: each invalid sequence becomes U+FFFD.
fn utf8(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::BitReader;
    use crate::bit_writer::BitWriter;
    use crate::error::ReadError;

    #[tag(unit)]
    #[test]
    fn reads_least_significant_bits_first() {
        // 0b1011_0101: bits read in the order 1, 0, 1, 0, 1, 1, 0, 1
        let data = [0b1011_0101];
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_bool(), Ok(true));
        assert_eq!(reader.read_bool(), Ok(false));
        assert_eq!(reader.read_bits(2), Ok(0b01));
        assert_eq!(reader.read_bits(4), Ok(0b1011));
        assert_eq!(reader.bit_position(), 8);
        assert_eq!(reader.bits_remaining(), 0);
    }

    #[tag(unit)]
    #[test]
    fn reads_a_value_spanning_two_bytes() {
        let data = [0xF0, 0x0F];
        let mut reader = BitReader::new(&data);
        reader.skip_bits(4);
        assert_eq!(reader.bits_remaining(), 12);
        assert_eq!(reader.read_bits(8), Ok(0xFF));
        assert_eq!(reader.bit_position(), 12);
        assert_eq!(reader.byte_position(), 1);
    }

    #[tag(unit)]
    #[test]
    fn reads_little_endian_integers() {
        let data = [
            0xAB, 0x34, 0x12, 0x78, 0x56, 0x34, 0x12, 1, 0, 0, 0, 2, 0, 0, 0,
        ];
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_u8(), Ok(0xAB));
        assert_eq!(reader.read_u16(), Ok(0x1234));
        assert_eq!(reader.read_u32(), Ok(0x1234_5678));
        assert_eq!(reader.read_u64(), Ok(0x0000_0002_0000_0001));
    }

    #[tag(unit)]
    #[test]
    fn reads_32_bits_but_no_more() {
        let data = [1, 0, 0, 0x80, 0];
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_bits(32), Ok(0x8000_0001));
        assert_eq!(
            reader.read_bits(33),
            Err(ReadError::InvalidBitCount { count: 33 })
        );
        assert_eq!(reader.bit_position(), 32);
    }

    #[tag(unit)]
    #[test]
    fn reads_up_to_8_bits_as_a_u8() {
        let data = [0b1110_1101, 0b0101_1110];
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_bits_u8::<3>(), Ok(0b101));
        assert_eq!(reader.read_bits_u8::<8>(), Ok(0b1101_1101));
        assert_eq!(reader.bit_position(), 11);
        assert_eq!(
            reader.read_bits_u8::<6>(),
            Err(ReadError::EndOfFile { bit: 11 })
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_up_to_16_bits_as_a_u16() {
        let data = [0xED, 0x5E, 0xFF];
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_bits_u16::<12>(), Ok(0xEED));
        assert_eq!(reader.read_bits_u16::<12>(), Ok(0xFF5));
        assert_eq!(
            reader.read_bits_u16::<1>(),
            Err(ReadError::EndOfFile { bit: 24 })
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_a_u32_of_all_ones() {
        let data = [0xFF; 4];
        assert_eq!(BitReader::new(&data).read_u32(), Ok(0xFFFF_FFFF));
    }

    #[tag(unit)]
    #[test]
    fn peek_does_not_move_forward() {
        let data = [0x2A];
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.peek_bits(8), Ok(0x2A));
        assert_eq!(reader.bit_position(), 0);
        assert_eq!(reader.peek_bits(9), Err(ReadError::EndOfFile { bit: 0 }));
        assert_eq!(reader.bit_position(), 0);
        assert_eq!(reader.read_u8(), Ok(0x2A));
    }

    #[tag(unit)]
    #[test]
    fn aligns_and_moves() {
        let data = [0; 4];
        let mut reader = BitReader::new(&data);
        reader.skip_bits(3);
        reader.align_to_byte();
        assert_eq!(reader.bit_position(), 8);
        reader.align_to_byte();
        assert_eq!(reader.bit_position(), 8);
        reader.set_byte_position(3);
        assert_eq!(reader.bit_position(), 24);
        reader.skip_bits(5);
        assert_eq!(reader.byte_position(), 3);
        reader.skip_bytes(2);
        assert_eq!(reader.bit_position(), 45);
        assert_eq!(reader.bits_remaining(), 0);
    }

    #[tag(unit)]
    #[test]
    fn reading_zero_bits_returns_zero_even_past_the_end() {
        assert_eq!(BitReader::new(&[]).read_bits(0), Ok(0));
        let data = [0];
        let mut reader = BitReader::new(&data);
        reader.skip_bits(20);
        assert_eq!(reader.read_bits(0), Ok(0));
        assert_eq!(reader.bit_position(), 20);
        assert_eq!(reader.bits_remaining(), 0);
    }

    #[tag(unit)]
    #[test]
    fn reports_the_end_of_data_with_the_position() {
        let data = [1];
        let mut reader = BitReader::new(&data);
        reader.skip_bits(3);
        assert_eq!(reader.read_bits(6), Err(ReadError::EndOfFile { bit: 3 }));
        assert_eq!(reader.bit_position(), 3);
        // exactly the remaining bits: no error
        assert_eq!(reader.read_bits(5), Ok(0));
        reader.skip_bits(2);
        assert_eq!(reader.read_bits(1), Err(ReadError::EndOfFile { bit: 10 }));
    }

    #[tag(unit)]
    #[test]
    fn typed_reads_report_the_end_of_data() {
        let data = [0; 3];
        let mut reader = BitReader::new(&data);
        reader.skip_bytes(3);
        let end = || ReadError::EndOfFile { bit: 24 };
        assert_eq!(reader.read_bool(), Err(end()));
        assert_eq!(reader.read_u8(), Err(end()));
        assert_eq!(reader.read_u16(), Err(end()));
        assert_eq!(reader.read_u32(), Err(end()));
        assert_eq!(reader.read_u64(), Err(end()));
        // the 32 least significant bits are read, the most significant ones are missing
        let data = [0; 4];
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_u64(), Err(ReadError::EndOfFile { bit: 32 }));
    }

    #[tag(unit)]
    #[test]
    fn reads_a_fixed_string_up_to_the_first_null() {
        let data = *b"Azula\0xx";
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_fixed_string(8), Ok("Azula".to_owned()));
        assert_eq!(reader.byte_position(), 8);
        let data = "héé".as_bytes();
        assert_eq!(
            BitReader::new(data).read_fixed_string(5),
            Ok("héé".to_owned())
        );
        assert_eq!(
            BitReader::new(b"abc").read_fixed_string(4),
            Err(ReadError::EndOfFile { bit: 24 })
        );
    }

    #[tag(unit)]
    #[test]
    fn replaces_invalid_utf8_with_the_replacement_character() {
        // invalid byte, then a truncated sequence (start of « é » without its continuation)
        let data = [b'a', 0xFF, b'b', 0xC3, 0];
        assert_eq!(
            BitReader::new(&data).read_fixed_string(5),
            Ok("a\u{FFFD}b\u{FFFD}".to_owned())
        );
        assert_eq!(
            BitReader::new(&data).read_8bit_string(),
            Ok("a\u{FFFD}b\u{FFFD}".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_a_null_terminated_8bit_string() {
        let data = *b"Ella\0Z";
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_8bit_string(), Ok("Ella".to_owned()));
        assert_eq!(reader.read_u8(), Ok(b'Z'));
        assert_eq!(
            BitReader::new(b"Ell").read_8bit_string(),
            Err(ReadError::EndOfFile { bit: 24 })
        );
    }

    #[tag(unit)]
    #[test]
    fn cuts_an_8bit_string_after_64_bytes() {
        // 70 bytes without a null: reading stops at the 64th, the next one is left to read
        let mut data = [b'a'; 70];
        data[64] = b'b';
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_8bit_string(), Ok("a".repeat(64)));
        assert_eq!(reader.byte_position(), 64);
        assert_eq!(reader.read_u8(), Ok(b'b'));
    }

    #[tag(unit)]
    #[test]
    fn reads_a_null_terminated_7bit_string() {
        let data = BitWriter::default()
            .write(u64::from(b'H'), 7)
            .write(u64::from(b'i'), 7)
            .write(0, 7)
            .bytes;
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_7bit_string(), Ok("Hi".to_owned()));
        assert_eq!(reader.bit_position(), 21);
        let data = BitWriter::default().write(u64::from(b'H'), 7).bytes;
        assert_eq!(
            BitReader::new(&data).read_7bit_string(),
            Err(ReadError::EndOfFile { bit: 7 })
        );
    }

    #[tag(unit)]
    #[test]
    fn cuts_a_7bit_string_after_32_characters() {
        let mut writer = BitWriter::default();
        for _ in 0..32 {
            writer = writer.write(u64::from(b'k'), 7);
        }
        let data = writer.write(u64::from(b'z'), 7).bytes;
        let mut reader = BitReader::new(&data);
        assert_eq!(reader.read_7bit_string(), Ok("k".repeat(32)));
        assert_eq!(reader.bit_position(), 32 * 7);
        assert_eq!(reader.read_bits(7), Ok(u32::from(b'z')));
    }
}
