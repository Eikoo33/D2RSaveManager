//! Rows of the codec tables that the reading of a save asks for: a row that is absent is an
//! error of the save.

use d2r_game_data::save_codec::{CodecTables, ItemBase, StatDefinition};

pub use d2r_game_data::codec_sources::{
    CodecSources, ItemTypes, SOURCES_105, SOURCES_105_EXPANSION, STAT_COUNT, stat_id,
};

use crate::error::ReadError;

/// Definition of stat `id`.
pub(crate) fn stat_of(tables: &CodecTables, id: u32) -> Result<&StatDefinition, ReadError> {
    tables.stat(id).ok_or(ReadError::UnknownStat { id })
}

/// Base item of the code (without spaces).
pub(crate) fn base_of<'a>(tables: &'a CodecTables, code: &str) -> Result<&'a ItemBase, ReadError> {
    tables.item(code).ok_or_else(|| ReadError::UnknownItem {
        code: code.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use d2r_game_data::save_codec::CodecTables;
    use d2r_test_tag::tag;

    use super::{base_of, stat_of};
    use crate::error::ReadError;

    #[tag(unit)]
    #[test]
    fn refuses_an_unknown_stat() {
        let unknown = |id| Err(ReadError::UnknownStat { id });
        let v105 = CodecTables::for_version(105);
        assert_eq!(stat_of(v105, 368), unknown(368));
        assert_eq!(stat_of(v105, 511), unknown(511));
        assert_eq!(stat_of(v105, 512), unknown(512));
        assert_eq!(stat_of(v105, u32::MAX), unknown(u32::MAX));
        assert_eq!(stat_of(CodecTables::for_version(97), 359), unknown(359));
        // in 99, two rows carry identifier 206 and none 207
        assert_eq!(stat_of(CodecTables::for_version(99), 207), unknown(207));
    }

    #[tag(unit)]
    #[test]
    fn refuses_an_unknown_item() {
        let unknown = |code: &str| {
            Err(ReadError::UnknownItem {
                code: code.to_owned(),
            })
        };
        let v105 = CodecTables::for_version(105);
        assert_eq!(base_of(v105, "zzzz"), unknown("zzzz"));
        // rows without a code (separators) create no item; the code is looked up as is
        assert_eq!(base_of(v105, ""), unknown(""));
        assert_eq!(base_of(v105, "uap "), unknown("uap "));
        assert_eq!(base_of(CodecTables::for_version(97), "wa1"), unknown("wa1"));
    }
}
