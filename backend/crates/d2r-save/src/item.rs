//! Save items: raw model (as decoded) and reading of an item.

use std::ops::Range;

use crate::bit_reader::BitReader;
use crate::codec_tables::{CodecTables, ItemBase, StatDefinition};
use crate::error::ReadError;
use crate::huffman::read_item_code;

/// Identified item.
pub const FLAG_IDENTIFIED: u32 = 0x0000_0010;
/// Ethereal item.
pub const FLAG_ETHEREAL: u32 = 0x0040_0000;
/// Compact item: code, position and only a few fields.
pub const FLAG_COMPACT: u32 = 0x0020_0000;
/// Ear of a character.
pub const FLAG_EAR: u32 = 0x0001_0000;
/// Low quality (item bought from the player): removed from the kept flags.
pub const FLAG_LOW_QUALITY: u32 = 0x0200_0000;
/// Flag with no known use, removed from the kept flags.
pub const FLAG_0X80000: u32 = 0x0008_0000;
/// Socketed item.
pub const FLAG_SOCKETED: u32 = 0x0000_0800;
/// Item with a personalized name.
pub const FLAG_PERSONALIZED: u32 = 0x0100_0000;
/// Item carrying a runeword.
pub const FLAG_RUNEWORD: u32 = 0x0400_0000;
/// Item carrying a chronicle.
pub const FLAG_CHRONICLE: u32 = 0x1000_0000;
/// Compact chronicle (a single entry).
pub const FLAG_COMPACT_CHRONICLE: u32 = 0x2000_0000;

/// Flags of an item, as saved on 32 bits (`FLAG_*` constants).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemFlags(u32);

impl ItemFlags {
    /// Flags of these saved `bits`.
    pub const fn new(bits: u32) -> ItemFlags {
        ItemFlags(bits)
    }

    /// Saved bits.
    pub fn bits(self) -> u32 {
        self.0
    }

    /// Identified item.
    pub fn is_identified(self) -> bool {
        self.0 & FLAG_IDENTIFIED != 0
    }

    /// Ethereal item.
    pub fn is_ethereal(self) -> bool {
        self.0 & FLAG_ETHEREAL != 0
    }

    /// Compact item.
    pub fn is_compact(self) -> bool {
        self.0 & FLAG_COMPACT != 0
    }

    /// Ear of a character.
    pub fn is_ear(self) -> bool {
        self.0 & FLAG_EAR != 0
    }

    /// Socketed item.
    pub fn is_socketed(self) -> bool {
        self.0 & FLAG_SOCKETED != 0
    }

    /// Item with a personalized name.
    pub fn is_personalized(self) -> bool {
        self.0 & FLAG_PERSONALIZED != 0
    }

    /// Item carrying a runeword.
    pub fn is_runeword(self) -> bool {
        self.0 & FLAG_RUNEWORD != 0
    }

    /// Item carrying a chronicle.
    pub fn has_chronicle(self) -> bool {
        self.0 & FLAG_CHRONICLE != 0
    }

    /// Chronicle with a single entry.
    pub fn has_compact_chronicle(self) -> bool {
        self.0 & FLAG_COMPACT_CHRONICLE != 0
    }
}

/// Quality of an item, saved on 4 bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    /// Inferior quality (1).
    Inferior,
    /// Normal quality (2).
    Normal,
    /// Superior quality (3).
    Superior,
    /// Magic quality (4).
    Magic,
    /// Set item (5).
    Set,
    /// Rare quality (6).
    Rare,
    /// Unique item (7).
    Unique,
    /// Crafted item (8).
    Crafted,
    /// Tempered item (9).
    Tempered,
    /// Value outside those of the game (0, 10 to 15).
    Unknown(u8),
}

impl From<u8> for Quality {
    /// Quality of the saved `value`.
    fn from(value: u8) -> Quality {
        match value {
            1 => Quality::Inferior,
            2 => Quality::Normal,
            3 => Quality::Superior,
            4 => Quality::Magic,
            5 => Quality::Set,
            6 => Quality::Rare,
            7 => Quality::Unique,
            8 => Quality::Crafted,
            9 => Quality::Tempered,
            _ => Quality::Unknown(value),
        }
    }
}

impl From<Quality> for u8 {
    /// Value saved for `quality`.
    fn from(quality: Quality) -> u8 {
        match quality {
            Quality::Inferior => 1,
            Quality::Normal => 2,
            Quality::Superior => 3,
            Quality::Magic => 4,
            Quality::Set => 5,
            Quality::Rare => 6,
            Quality::Unique => 7,
            Quality::Crafted => 8,
            Quality::Tempered => 9,
            Quality::Unknown(value) => value,
        }
    }
}

/// Data saved for the quality of an item: each variant holds exactly what the file holds
/// for its quality.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualityData {
    /// Inferior quality: row of `lowqualityitems.txt` (3 bits); none for an item bought from
    /// the player, saved without quality.
    Inferior {
        /// Row of the low quality name.
        row: Option<u8>,
    },
    /// Normal quality: affix of a charm, none for another item.
    Normal {
        /// Affix of a charm.
        charm_affix: Option<CharmAffix>,
    },
    /// Superior quality: index of the superior attributes (3 bits).
    Superior {
        /// Index of the superior attributes.
        row: u8,
    },
    /// Magic quality: prefix and suffix (11 bits each, 0 for none).
    Magic {
        /// Row of `magicprefix.txt`.
        prefix: u16,
        /// Row of `magicsuffix.txt`.
        suffix: u16,
    },
    /// Set item: row of `setitems.txt` (12 bits).
    Set {
        /// Row of the set item.
        row: u16,
    },
    /// Rare quality: name and affixes.
    Rare(RareAffixes),
    /// Unique item: row of `uniqueitems.txt` (12 bits).
    Unique {
        /// Row of the unique item.
        row: u16,
    },
    /// Crafted item: name and affixes, as a rare item.
    Crafted(RareAffixes),
    /// Tempered item: name only.
    Tempered(RareName),
    /// Value outside those of the game (0, 10 to 15): no data.
    Unknown(u8),
}

impl QualityData {
    /// Quality these data belong to.
    pub fn kind(&self) -> Quality {
        match self {
            QualityData::Inferior { .. } => Quality::Inferior,
            QualityData::Normal { .. } => Quality::Normal,
            QualityData::Superior { .. } => Quality::Superior,
            QualityData::Magic { .. } => Quality::Magic,
            QualityData::Set { .. } => Quality::Set,
            QualityData::Rare(_) => Quality::Rare,
            QualityData::Unique { .. } => Quality::Unique,
            QualityData::Crafted(_) => Quality::Crafted,
            QualityData::Tempered(_) => Quality::Tempered,
            QualityData::Unknown(value) => Quality::Unknown(*value),
        }
    }
}

/// Affix of a normal charm: a magic prefix or suffix (11 bits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharmAffix {
    /// Row of `magicprefix.txt`.
    Prefix(u16),
    /// Row of `magicsuffix.txt`.
    Suffix(u16),
}

/// The two name words of a rare, crafted or tempered item (8 bits each, 0 for none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RareName {
    /// First word, from 1 over the rare suffixes then the rare prefixes.
    pub first: u8,
    /// Second word, numbered as the first.
    pub second: u8,
}

/// Name and affixes of a rare or crafted item: up to three prefixes and three suffixes
/// (11 bits each), each announced by a bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RareAffixes {
    /// Name words.
    pub name: RareName,
    /// Prefixes, by slot.
    pub prefixes: [Option<u16>; 3],
    /// Suffixes, by slot.
    pub suffixes: [Option<u16>; 3],
}

/// Mode of an item, saved on 3 bits: where it lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Stored in a grid, located by its page (0).
    Stored,
    /// Equipped, located by its body location (1).
    Equipped,
    /// In the belt (2).
    Belt,
    /// On the ground, located by its coordinates (3).
    Ground,
    /// Held by the cursor (4).
    Cursor,
    /// Any other value (5 to 7).
    Other(u8),
}

impl From<u8> for Mode {
    /// Mode of the saved `value`.
    fn from(value: u8) -> Mode {
        match value {
            0 => Mode::Stored,
            1 => Mode::Equipped,
            2 => Mode::Belt,
            3 => Mode::Ground,
            4 => Mode::Cursor,
            _ => Mode::Other(value),
        }
    }
}

impl From<Mode> for u8 {
    /// Value saved for `mode`.
    fn from(mode: Mode) -> u8 {
        match mode {
            Mode::Stored => 0,
            Mode::Equipped => 1,
            Mode::Belt => 2,
            Mode::Ground => 3,
            Mode::Cursor => 4,
            Mode::Other(value) => value,
        }
    }
}

/// Flags read but not kept. `+` rather than `|`: the bits do not overlap, and `^` would be
/// an equivalent mutant.
const REMOVED_FLAGS: u32 = FLAG_LOW_QUALITY + FLAG_0X80000;
/// Defense of an armor.
const STAT_DEFENSE: u32 = 31;
/// Current durability.
const STAT_DURABILITY: u32 = 72;
/// Maximum durability.
const STAT_MAX_DURABILITY: u32 = 73;
/// Number of sockets.
const STAT_SOCKETS: u32 = 194;
/// Difficulty of a quest item.
const STAT_QUEST_DIFFICULTY: u32 = 356;
/// Identifier that ends a stat list.
const STAT_TERMINATOR: u32 = 511;
/// Items whose stack size is saved, in versions 100 and 101.
const STACKABLE_V100: [&str; 81] = [
    "rvs", "rvl", "gcv", "gfv", "gsv", "gzv", "gpv", "gcy", "gfy", "gsy", "gly", "gpy", "gcb",
    "gfb", "gsb", "glb", "gpb", "gcg", "gfg", "gsg", "glg", "gpg", "gcr", "gfr", "gsr", "glr",
    "gpr", "gcw", "gfw", "gsw", "glw", "gpw", "skc", "skf", "sku", "skl", "skz", "r01", "r02",
    "r03", "r04", "r05", "r06", "r07", "r08", "r09", "r10", "r11", "r12", "r13", "r14", "r15",
    "r16", "r17", "r18", "r19", "r20", "r21", "r22", "r23", "r24", "r25", "r26", "r27", "r28",
    "r29", "r30", "r31", "r32", "r33", "pk1", "pk2", "pk3", "dhn", "bey", "mbr", "toa", "tes",
    "ceh", "bet", "fed",
];

/// Stat of an item: identifier, layer (parameter) and value.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemStat {
    /// Identifier (row of `itemstatcost.txt`).
    pub id: i32,
    /// Layer: parameter of the stat (skill, class…).
    pub layer: i32,
    /// Value, `Save Add` already subtracted.
    pub value: i32,
}

/// Raw item, as decoded from a save.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    /// Flags, without low quality nor 0x80000.
    pub flags: ItemFlags,
    /// Item code, without spaces.
    pub code: String,
    /// Mode: where the item lies.
    pub mode: Mode,
    /// Body location (equipped item), 1 to 12. For an item of `Character::items`, 4 and 5 are the
    /// hands of the tab I of the game, 11 and 12 those of the tab II
    /// ([`weapon_set`](crate::weapon_set)); elsewhere, the slot of the file.
    pub body_location: u8,
    /// Column (or x coordinate on the ground); for an equipped item, its slot in the file.
    pub x: u16,
    /// Row (or y coordinate on the ground).
    pub y: u16,
    /// Storage page: 0 inventory, 3 cube, 4 stash; none on the ground or when the file saves 0.
    pub page: Option<u8>,
    /// Item level.
    pub level: i32,
    /// Quality and its data.
    pub quality: QualityData,
    /// Runeword identifier, none otherwise.
    pub runeword_id: Option<u16>,
    /// Personalized name.
    pub personalized_name: Option<String>,
    /// Character name of an ear.
    pub ear_name: Option<String>,
    /// Character level of an ear.
    pub ear_level: i32,
    /// Defense of an armor.
    pub defense: Option<i32>,
    /// Maximum durability.
    pub max_durability: Option<i32>,
    /// Current durability.
    pub durability: Option<i32>,
    /// Quantity (stackable items).
    pub quantity: Option<u16>,
    /// Advanced stack size (versions 100 and later).
    pub stack_size: Option<u8>,
    /// Number of sockets, on the `Save Bits` of the sockets stat.
    pub total_sockets: u32,
    /// Number of filled sockets (socketed items that follow).
    pub filled_sockets: u8,
    /// Difficulty of a quest item, none otherwise.
    pub quest_difficulty: Option<i32>,
    /// Graphic variant (charms, rings, amulets, jewels…), from 0 to 7, none otherwise.
    pub graphic: Option<u8>,
    /// Automatic affix: row of `automagic.txt` (11 bits), none without one.
    pub auto_affix: Option<u16>,
    /// Unique identifier of a complete item (the 32 bits after its number of socketed
    /// items); none for a compact item and for an item bought from the player.
    pub identifier: Option<u32>,
    /// Own stats.
    pub stats: Vec<ItemStat>,
    /// Bonus lists of a set item, in the order of the bits of `set_bonus_mask`.
    pub set_bonus_stats: Vec<Vec<ItemStat>>,
    /// Bonus lists a set item carries, 5 bits: bit `n` set for the list of the columns
    /// `aprop{n + 1}a` / `aprop{n + 1}b` of `setitems.txt`; 0 for another item.
    pub set_bonus_mask: u8,
    /// Runeword stats.
    pub runeword_stats: Vec<ItemStat>,
    /// Socketed items.
    pub socketed: Vec<Item>,
    /// Bytes the item occupies in the data it was read from (absolute positions), its
    /// socketed items included; empty for an item that was not read.
    pub byte_range: Range<usize>,
}

impl Item {
    /// Empty item carrying these flags: level 1, normal quality without charm affix, no page,
    /// runeword, quest difficulty, graphic nor automatic affix, zero or empty elsewhere.
    pub fn new(flags: u32) -> Item {
        let flags = ItemFlags::new(flags);
        Item {
            flags,
            code: String::new(),
            mode: Mode::Stored,
            body_location: 0,
            x: 0,
            y: 0,
            page: None,
            level: 1,
            quality: QualityData::Normal { charm_affix: None },
            runeword_id: None,
            personalized_name: None,
            ear_name: None,
            ear_level: 0,
            defense: None,
            max_durability: None,
            durability: None,
            quantity: None,
            stack_size: None,
            total_sockets: 0,
            filled_sockets: 0,
            quest_difficulty: None,
            graphic: None,
            auto_affix: None,
            identifier: None,
            stats: Vec::new(),
            set_bonus_stats: Vec::new(),
            set_bonus_mask: 0,
            runeword_stats: Vec::new(),
            socketed: Vec::new(),
            byte_range: 0..0,
        }
    }

    /// Compact item: its flags announce it.
    pub fn is_compact(&self) -> bool {
        self.flags.is_compact()
    }
}

/// Marker of an item list, `JM`.
pub const ITEM_LIST_MARKER: u16 = 0x4D4A;

/// Where an item list lies in its file, in absolute byte positions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemListSpan {
    /// Position of the number of items (16 bits, after the `JM` marker).
    pub count_offset: usize,
    /// Bytes of the items, socketed items included: from the start of the first item to the
    /// end of the last one; empty, just after the count, for an empty list.
    pub items: Range<usize>,
}

/// Reads an item list: the `JM` marker, the number of items on 16 bits, then each item;
/// returns the items and where the list lies.
pub fn read_item_list(
    reader: &mut BitReader<'_>,
    version: u32,
    tables: &CodecTables,
) -> Result<(Vec<Item>, ItemListSpan), ReadError> {
    let marker = reader.read_u16()?;
    if marker != ITEM_LIST_MARKER {
        return Err(ReadError::ItemListExpected { found: marker });
    }
    let count_offset = reader.byte_position();
    let count = reader.read_u16()?;
    let start = reader.byte_position();
    let items = (0..count)
        .map(|_| read_item(reader, version, tables))
        .collect::<Result<_, _>>()?;
    let span = ItemListSpan {
        count_offset,
        items: start..reader.byte_position(),
    };
    Ok((items, span))
}

/// Reads an item of a save of version 97 to 105, then aligns to the next byte.
/// An error after the flags is wrapped in [`ReadError::UnreadableItem`].
pub fn read_item(
    reader: &mut BitReader<'_>,
    version: u32,
    tables: &CodecTables,
) -> Result<Item, ReadError> {
    let start = reader.byte_position();
    let flags = reader.read_u32()?;
    let mut item = Item::new(flags & !REMOVED_FLAGS);
    let outcome = if item.is_compact() {
        read_compact(reader, &mut item, version, tables).map(|()| 0)
    } else {
        let bought = flags & FLAG_LOW_QUALITY != 0;
        read_complete(reader, &mut item, bought, version, tables)
    };
    let socketed = match outcome {
        Ok(socketed) => socketed,
        Err(cause) => {
            return Err(ReadError::UnreadableItem {
                code: item.code,
                bit: reader.bit_position(),
                cause: Box::new(cause),
            });
        }
    };
    reader.align_to_byte();
    // an error of a socketed item is already wrapped by it: it is passed up as is
    for _ in 0..socketed {
        item.socketed.push(read_item(reader, version, tables)?);
    }
    item.filled_sockets = socketed;
    item.byte_range = start..reader.byte_position();
    Ok(item)
}

/// Rest of a compact item: format, position, code (or ear), quest difficulty, realm data
/// and stack size.
fn read_compact(
    reader: &mut BitReader<'_>,
    item: &mut Item,
    version: u32,
    tables: &CodecTables,
) -> Result<(), ReadError> {
    read_format_and_position(reader, item)?;
    if item.flags.is_ear() {
        item.code = "ear".to_owned();
        read_ear(reader, item, version)?;
    } else {
        item.code = read_code(reader)?;
        if tables.item(&item.code)?.gold {
            read_gold(reader)?;
        }
    }
    let base = tables.item(&item.code)?;
    if base.quest && base.quest_difficulty {
        let stat = tables.stat(STAT_QUEST_DIFFICULTY)?;
        item.quest_difficulty = Some(read_value(reader, stat)?);
    }
    read_realm_data(reader)?;
    read_stack_size(reader, item, version)
}

/// Rest of a complete item; returns the number of socketed items following it. An item
/// bought from the player (low quality) stops after its code.
fn read_complete(
    reader: &mut BitReader<'_>,
    item: &mut Item,
    bought: bool,
    version: u32,
    tables: &CodecTables,
) -> Result<u8, ReadError> {
    read_format_and_position(reader, item)?;
    item.code = read_code(reader)?;
    if bought {
        item.quality = QualityData::Inferior { row: None };
        return Ok(0);
    }
    let socketed = reader.read_bits_u8::<3>()?;
    item.identifier = Some(reader.read_u32()?);
    item.level = (reader.read_bits(7)? as i32).max(1);
    let quality = Quality::from(reader.read_bits_u8::<4>()?);
    if reader.read_bool()? {
        item.graphic = Some(reader.read_bits_u8::<3>()?);
    }
    if reader.read_bool()? {
        item.auto_affix = Some(reader.read_bits_u16::<11>()?);
    }
    let base = tables.item(&item.code)?;
    item.quality = read_quality_data(reader, quality, base)?;
    if item.flags.is_runeword() {
        item.runeword_id = Some(reader.read_u16()?);
    }
    if item.flags.is_ear() {
        read_ear(reader, item, version)?;
    } else if item.flags.is_personalized() {
        item.personalized_name = Some(read_name(reader, version)?);
    }
    read_realm_data(reader)?;
    if base.armor {
        item.defense = Some(read_value(reader, tables.stat(STAT_DEFENSE)?)?);
        read_durability(reader, item, tables)?;
    } else if base.weapon {
        read_durability(reader, item, tables)?;
    } else if base.gold {
        read_gold(reader)?;
    }
    read_quantity(reader, item, base, version)?;
    if item.flags.is_socketed() {
        let stat = tables.stat(STAT_SOCKETS)?;
        item.total_sockets = reader.read_bits(stat.save_bits)?;
    }
    item.set_bonus_mask = if quality == Quality::Set {
        reader.read_bits_u8::<5>()?
    } else {
        0
    };
    read_stats(reader, tables, &mut item.stats)?;
    // one bonus list per bit set in the mask, from least to most significant
    for bit in 0..5 {
        if item.set_bonus_mask & (1 << bit) != 0 {
            let mut bonus = Vec::new();
            read_stats(reader, tables, &mut bonus)?;
            item.set_bonus_stats.push(bonus);
        }
    }
    if item.flags.is_runeword() {
        read_stats(reader, tables, &mut item.runeword_stats)?;
    }
    read_chronicle(reader, item, version)?;
    read_stack_size(reader, item, version)?;
    Ok(socketed)
}

/// Chronicle (versions 100 and later, if the flag announces it): 16 bits, 32 more if it is
/// not compact, then its 64-bit entries, skipped unchecked (a single one if it is
/// compact, otherwise a 4-bit count, 8 at most).
fn read_chronicle(reader: &mut BitReader<'_>, item: &Item, version: u32) -> Result<(), ReadError> {
    if version <= 99 || !item.flags.has_chronicle() {
        return Ok(());
    }
    reader.read_u16()?;
    let entries = if item.flags.has_compact_chronicle() {
        1
    } else {
        reader.read_u32()?;
        reader.read_bits(4)?.min(8)
    };
    reader.skip_bits(64 * u64::from(entries));
    Ok(())
}

/// Item format version (read to move forward, its value is unused), then position.
fn read_format_and_position(reader: &mut BitReader<'_>, item: &mut Item) -> Result<(), ReadError> {
    reader.read_bits(1)?;
    reader.read_bits(2)?;
    read_position(reader, item)
}

/// Huffman code of the item, without its spaces.
fn read_code(reader: &mut BitReader<'_>) -> Result<String, ReadError> {
    Ok(read_item_code(reader)?.trim_matches(' ').to_owned())
}

/// Ear: 3 bits (class), 7-bit level, then character name.
fn read_ear(reader: &mut BitReader<'_>, item: &mut Item, version: u32) -> Result<(), ReadError> {
    reader.read_bits(3)?;
    item.ear_level = reader.read_bits(7)? as i32;
    item.ear_name = Some(read_name(reader, version)?);
    Ok(())
}

/// Value of a stat: `Save Bits` bits, minus `Save Add`.
fn read_value(reader: &mut BitReader<'_>, stat: &StatDefinition) -> Result<i32, ReadError> {
    Ok(reader.read_bits(stat.save_bits)? as i32 - stat.save_add)
}

/// Data specific to the item's `quality`; an unknown quality has none.
fn read_quality_data(
    reader: &mut BitReader<'_>,
    quality: Quality,
    base: &ItemBase,
) -> Result<QualityData, ReadError> {
    Ok(match quality {
        Quality::Inferior => QualityData::Inferior {
            row: Some(reader.read_bits_u8::<3>()?),
        },
        Quality::Normal => QualityData::Normal {
            charm_affix: read_normal_data(reader, base)?,
        },
        Quality::Superior => QualityData::Superior {
            row: reader.read_bits_u8::<3>()?,
        },
        Quality::Magic => QualityData::Magic {
            prefix: reader.read_bits_u16::<11>()?,
            suffix: reader.read_bits_u16::<11>()?,
        },
        Quality::Set => QualityData::Set {
            row: reader.read_bits_u16::<12>()?,
        },
        Quality::Rare => QualityData::Rare(read_rare_affixes(reader)?),
        Quality::Unique => QualityData::Unique {
            row: reader.read_bits_u16::<12>()?,
        },
        Quality::Crafted => QualityData::Crafted(read_rare_affixes(reader)?),
        Quality::Tempered => QualityData::Tempered(read_rare_name(reader)?),
        Quality::Unknown(value) => QualityData::Unknown(value),
    })
}

/// Name and affixes of a rare or crafted item: two name words, then three prefix and suffix
/// slots, each affix announced by a bit.
fn read_rare_affixes(reader: &mut BitReader<'_>) -> Result<RareAffixes, ReadError> {
    let name = read_rare_name(reader)?;
    let mut prefixes = [None; 3];
    let mut suffixes = [None; 3];
    for (prefix, suffix) in prefixes.iter_mut().zip(&mut suffixes) {
        *prefix = read_optional_affix(reader)?;
        *suffix = read_optional_affix(reader)?;
    }
    Ok(RareAffixes {
        name,
        prefixes,
        suffixes,
    })
}

/// Affix of 11 bits announced by a bit, none if the bit is 0.
fn read_optional_affix(reader: &mut BitReader<'_>) -> Result<Option<u16>, ReadError> {
    Ok(if reader.read_bool()? {
        Some(reader.read_bits_u16::<11>()?)
    } else {
        None
    })
}

/// The two name words of a rare, crafted or tempered item.
fn read_rare_name(reader: &mut BitReader<'_>) -> Result<RareName, ReadError> {
    Ok(RareName {
        first: reader.read_u8()?,
        second: reader.read_u8()?,
    })
}

/// Normal quality: affix of a charm (prefix if the bit is 1, suffix otherwise), returned;
/// 10 bits of a body part (except a player's part), 5 bits of a scroll or a book, skipped.
fn read_normal_data(
    reader: &mut BitReader<'_>,
    base: &ItemBase,
) -> Result<Option<CharmAffix>, ReadError> {
    if base.charm {
        let affix = if reader.read_bool()? {
            CharmAffix::Prefix
        } else {
            CharmAffix::Suffix
        };
        return Ok(Some(affix(reader.read_bits_u16::<11>()?)));
    }
    if base.body_part && !base.player_part {
        reader.read_bits(10)?;
    } else if base.scroll_or_book {
        reader.read_bits(5)?;
    }
    Ok(None)
}

/// Maximum durability, then current one if the maximum is positive.
fn read_durability(
    reader: &mut BitReader<'_>,
    item: &mut Item,
    tables: &CodecTables,
) -> Result<(), ReadError> {
    let maximum = read_value(reader, tables.stat(STAT_MAX_DURABILITY)?)?;
    item.max_durability = Some(maximum);
    if maximum > 0 {
        item.durability = Some(read_value(reader, tables.stat(STAT_DURABILITY)?)?);
    }
    Ok(())
}

/// 9-bit quantity: announced by a bit since version 105, limited to stackable items
/// before.
fn read_quantity(
    reader: &mut BitReader<'_>,
    item: &mut Item,
    base: &ItemBase,
    version: u32,
) -> Result<(), ReadError> {
    let present = if version > 104 {
        reader.read_bool()?
    } else {
        base.stackable
    };
    if present {
        item.quantity = Some(reader.read_bits_u16::<9>()?);
    }
    Ok(())
}

/// Stat list: 9-bit identifier (511 ends it), layer on `Save Param Bits`, value, then the
/// values of its paired stats.
fn read_stats(
    reader: &mut BitReader<'_>,
    tables: &CodecTables,
    stats: &mut Vec<ItemStat>,
) -> Result<(), ReadError> {
    loop {
        let id = reader.read_bits(9)?;
        if id == STAT_TERMINATOR {
            return Ok(());
        }
        let stat = tables.stat(id)?;
        let layer = reader.read_bits(stat.save_param_bits)? as i32;
        let value = read_value(reader, stat)?;
        stats.push(ItemStat {
            id: id as i32,
            layer,
            value,
        });
        for &paired in paired_stats(id) {
            let value = read_value(reader, tables.stat(paired)?)?;
            stats.push(ItemStat {
                id: paired as i32,
                layer: 0,
                value,
            });
        }
    }
}

/// Stats saved right after this one, without identifier nor layer (minimum and maximum
/// elemental damage and duration).
fn paired_stats(id: u32) -> &'static [u32] {
    match id {
        17 => &[18],
        48 => &[49],
        50 => &[51],
        52 => &[53],
        54 => &[55, 56],
        57 => &[58, 59],
        _ => &[],
    }
}

/// Mode, then coordinates on the ground or body location, column, row and page.
fn read_position(reader: &mut BitReader<'_>, item: &mut Item) -> Result<(), ReadError> {
    item.mode = Mode::from(reader.read_bits_u8::<3>()?);
    if item.mode == Mode::Ground {
        item.x = reader.read_u16()?;
        item.y = reader.read_u16()?;
    } else {
        item.body_location = reader.read_bits_u8::<4>()?;
        item.x = reader.read_bits_u16::<4>()?;
        item.y = reader.read_bits_u16::<4>()?;
        // the file saves the page + 1, 0 for none
        item.page = reader.read_bits_u8::<3>()?.checked_sub(1);
    }
    Ok(())
}

/// Name: 8-bit characters after version 97, 7-bit ones up to it.
fn read_name(reader: &mut BitReader<'_>, version: u32) -> Result<String, ReadError> {
    if version > 97 {
        reader.read_8bit_string()
    } else {
        reader.read_7bit_string()
    }
}

/// Gold amount: read to move forward (on 32 bits if the first bit announces it, otherwise
/// 12), then one bit.
fn read_gold(reader: &mut BitReader<'_>) -> Result<(), ReadError> {
    let large = reader.read_bool()?;
    reader.read_bits(if large { 32 } else { 12 })?;
    reader.read_bool()?;
    Ok(())
}

/// Realm data: 4 × 32 bits if a bit announces them, skipped unchecked.
fn read_realm_data(reader: &mut BitReader<'_>) -> Result<(), ReadError> {
    if reader.read_bool()? {
        reader.skip_bits(4 * 32);
    }
    Ok(())
}

/// Stack size: never up to version 99, for the items of the list in 100 and 101, announced
/// by a bit afterwards.
fn read_stack_size(
    reader: &mut BitReader<'_>,
    item: &mut Item,
    version: u32,
) -> Result<(), ReadError> {
    let present = match version {
        ..=99 => false,
        100 | 101 => STACKABLE_V100.contains(&item.code.as_str()),
        _ => reader.read_bool()?,
    };
    if present {
        item.stack_size = Some(reader.read_u8()?);
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use d2r_test_tag::tag;

    use super::{
        CharmAffix, FLAG_0X80000, FLAG_CHRONICLE, FLAG_COMPACT, FLAG_COMPACT_CHRONICLE, FLAG_EAR,
        FLAG_ETHEREAL, FLAG_LOW_QUALITY, FLAG_PERSONALIZED, FLAG_RUNEWORD, FLAG_SOCKETED, Item,
        ItemFlags, ItemListSpan, ItemStat, Mode, Quality, QualityData, RareAffixes, RareName,
        read_item, read_item_list,
    };
    use crate::bit_reader::BitReader;
    use crate::bit_writer::BitWriter;
    use crate::codec_tables::{CodecSources, CodecTables};
    use crate::error::ReadError;

    const IDENTIFIED: u32 = super::FLAG_IDENTIFIED;
    const COMPACT: u32 = FLAG_COMPACT | IDENTIFIED;

    /// Start of a stored item: flags, format version (3 bits), mode, body location, column,
    /// row, page + 1.
    pub(crate) fn stored(flags: u32, body_location: u64, x: u64, y: u64, page: i64) -> BitWriter {
        BitWriter::default()
            .write(u64::from(flags), 32)
            .write(0, 3)
            .write(0, 3)
            .write(body_location, 4)
            .write(x, 4)
            .write(y, 4)
            .write((page + 1) as u64, 3)
    }

    /// Item list: `JM`, count, then the items.
    pub(crate) fn list(items: &[Vec<u8>]) -> Vec<u8> {
        let header = BitWriter::default()
            .write(0x4D4A, 16)
            .write(items.len() as u64, 16)
            .bytes;
        [header, items.concat()].concat()
    }

    /// Size of an item list header: the `JM` marker and the number of items.
    pub(crate) const LIST_HEADER_SIZE: usize = 4;

    /// Size of a compact rune, in bytes, in every version but 100 and 101.
    pub(crate) const RUNE_SIZE: usize = 10;

    /// Where a list of `runes` runes lies, its count at `count_offset`.
    pub(crate) fn rune_list_span(count_offset: usize, runes: usize) -> ItemListSpan {
        let start = count_offset + 2;
        ItemListSpan {
            count_offset,
            items: start..start + runes * RUNE_SIZE,
        }
    }

    /// Compact Ral rune (r08), in column x, in the version's format.
    pub(crate) fn rune(version: u32, x: u64) -> Vec<u8> {
        let writer = stored(COMPACT, 0, x, 0, 0).write_code("r08 ").write(0, 1);
        match version {
            ..=99 => writer,
            100 | 101 => writer.write(1, 8),
            _ => writer.write(0, 1),
        }
        .bytes
    }

    /// The expected rune in column `x`, read from byte `start`: every field, those it does
    /// not read at their default value.
    pub(crate) fn expected_rune(x: u16, start: usize) -> Item {
        Item {
            flags: ItemFlags::new(COMPACT),
            code: "r08".to_owned(),
            mode: Mode::Stored,
            body_location: 0,
            x,
            y: 0,
            page: Some(0),
            level: 1,
            quality: QualityData::Normal { charm_affix: None },
            runeword_id: None,
            personalized_name: None,
            ear_name: None,
            ear_level: 0,
            defense: None,
            max_durability: None,
            durability: None,
            quantity: None,
            stack_size: None,
            total_sockets: 0,
            filled_sockets: 0,
            quest_difficulty: None,
            graphic: None,
            auto_affix: None,
            identifier: None,
            stats: Vec::new(),
            set_bonus_stats: Vec::new(),
            set_bonus_mask: 0,
            runeword_stats: Vec::new(),
            socketed: Vec::new(),
            byte_range: start..start + RUNE_SIZE,
        }
    }

    fn read(version: u32, bytes: &[u8]) -> Result<Item, ReadError> {
        read_item(
            &mut BitReader::new(bytes),
            version,
            CodecTables::for_version(version),
        )
    }

    /// Reads the items one after another: checks that each one stops at the right byte and
    /// records the range of its bytes.
    fn read_all(version: u32, items: &[&[u8]]) -> Vec<Item> {
        let bytes = items.concat();
        let mut reader = BitReader::new(&bytes);
        let mut start = 0;
        let read = items
            .iter()
            .map(|item| {
                let read =
                    read_item(&mut reader, version, CodecTables::for_version(version)).unwrap();
                assert_eq!(read.byte_range, start..start + item.len());
                start += item.len();
                read
            })
            .collect();
        assert_eq!(reader.bits_remaining(), 0);
        read
    }

    #[tag(unit)]
    #[test]
    fn reads_a_compact_rune_with_the_default_values() {
        assert_eq!(read(105, &rune(105, 7)), Ok(expected_rune(7, 0)));
        assert_eq!(
            read_all(105, &[&rune(105, 1), &rune(105, 2)]),
            [expected_rune(1, 0), expected_rune(2, RUNE_SIZE)]
        );
    }

    #[tag(unit)]
    #[test]
    fn removes_low_quality_and_0x80000_from_the_flags() {
        let flags = COMPACT | FLAG_LOW_QUALITY | FLAG_0X80000 | 0x8000_0000;
        let bytes = stored(flags, 0, 7, 0, 0)
            .write_code("r08 ")
            .write(0, 2)
            .bytes;
        let item = read(105, &bytes).unwrap();
        assert_eq!(item.flags, ItemFlags::new(COMPACT | 0x8000_0000));
        assert!(item.is_compact());
    }

    #[tag(unit)]
    #[test]
    fn reads_the_position_of_a_stored_item() {
        let bytes = stored(COMPACT, 5, 9, 3, 4)
            .write_code("r08 ")
            .write(0, 2)
            .bytes;
        let item = read(105, &bytes).unwrap();
        assert_eq!((item.mode, item.body_location), (Mode::Stored, 5));
        assert_eq!((item.x, item.y, item.page), (9, 3, Some(4)));
        // page 0 in the file: none
        let bytes = stored(COMPACT, 0, 0, 0, -1)
            .write_code("r08 ")
            .write(0, 2)
            .bytes;
        assert_eq!(read(105, &bytes).unwrap().page, None);
    }

    #[tag(unit)]
    #[test]
    fn reads_an_item_on_the_ground() {
        let bytes = BitWriter::default()
            .write(u64::from(COMPACT), 32)
            .write(0, 3)
            .write(3, 3)
            .write(300, 16)
            .write(1000, 16)
            .write_code("r08 ")
            .write(0, 2)
            .bytes;
        let item = read(105, &bytes).unwrap();
        assert_eq!((item.mode, item.x, item.y), (Mode::Ground, 300, 1000));
        assert_eq!((item.body_location, item.page), (0, None));
    }

    #[tag(unit)]
    #[test]
    fn reads_a_compact_ear_with_an_8bit_name() {
        let bytes = stored(COMPACT | FLAG_EAR, 0, 4, 1, 0)
            .write(2, 3)
            .write(57, 7)
            .write_8bit_string("Zoé")
            .write(0, 2)
            .bytes;
        assert_eq!(
            read(105, &bytes),
            Ok(Item {
                flags: ItemFlags::new(COMPACT | FLAG_EAR),
                code: "ear".to_owned(),
                y: 1,
                ear_name: Some("Zoé".to_owned()),
                ear_level: 57,
                byte_range: 0..bytes.len(),
                ..expected_rune(4, 0)
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn names_are_7bit_characters_up_to_version_97() {
        let ear = |string: fn(BitWriter, &str) -> BitWriter| {
            string(
                stored(COMPACT | FLAG_EAR, 0, 0, 0, 0)
                    .write(1, 3)
                    .write(9, 7),
                "Kain",
            )
            .write(0, 1)
            .bytes
        };
        let ear_7bit = ear(BitWriter::write_7bit_string);
        let items = read_all(97, &[&ear_7bit, &rune(97, 5)]);
        assert_eq!(items[0].ear_name.as_deref(), Some("Kain"));
        assert_eq!(items[0].ear_level, 9);
        assert_eq!(items[1], expected_rune(5, ear_7bit.len()));
        let ear = read(98, &ear(BitWriter::write_8bit_string)).unwrap();
        assert_eq!(ear.ear_name.as_deref(), Some("Kain"));
    }

    #[tag(unit)]
    #[test]
    fn skips_the_gold_amount_of_a_compact_item() {
        // small amount: 12 bits, then one bit; then realm (no) and stack (yes, 77)
        let small = stored(COMPACT, 0, 0, 0, 0)
            .write_code("gld ")
            .write(0, 1)
            .write(0x800, 12)
            .write(0, 1)
            .write(0, 1)
            .write(1, 1)
            .write(77, 8)
            .bytes;
        // large amount: 32 bits
        let large = stored(COMPACT, 0, 0, 0, 0)
            .write_code("gld ")
            .write(1, 1)
            .write(123_456, 32)
            .write(0, 1)
            .write(0, 1)
            .write(1, 1)
            .write(78, 8)
            .bytes;
        let items = read_all(105, &[&small, &large, &rune(105, 3)]);
        assert_eq!(items[0].code, "gld");
        assert_eq!(items[0].stack_size, Some(77));
        assert_eq!(items[1].stack_size, Some(78));
        assert_eq!(items[2], expected_rune(3, small.len() + large.len()));
    }

    #[tag(unit)]
    #[test]
    fn skips_the_realm_data() {
        for version in [97, 105] {
            let mut writer = stored(COMPACT, 0, 0, 0, 0).write_code("r08 ").write(1, 1);
            for _ in 0..4 {
                writer = writer.write(0xFFFF_FFFF, 32);
            }
            if version > 101 {
                writer = writer.write(0, 1);
            }
            let items = read_all(version, &[&writer.bytes, &rune(version, 6)]);
            assert_eq!(items[1], expected_rune(6, writer.bytes.len()), "v{version}");
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_difficulty_of_quest_items() {
        // Book of Skill (bks): 2-bit difficulty
        let book = stored(COMPACT, 0, 0, 0, 0)
            .write_code("bks ")
            .write(2, 2)
            .write(0, 2)
            .bytes;
        let book = read(105, &book).unwrap();
        assert_eq!(book.quest_difficulty, Some(2));
        assert_eq!(book.stack_size, None);
        // Horadric Cube (box): quest item without difficulty
        let cube = stored(COMPACT, 0, 0, 0, 0)
            .write_code("box ")
            .write(0, 1)
            .write(1, 1)
            .write(5, 8)
            .bytes;
        let cube = read(105, &cube).unwrap();
        assert_eq!(cube.quest_difficulty, None);
        assert_eq!(cube.stack_size, Some(5));
    }

    #[tag(unit)]
    #[test]
    fn subtracts_save_add_from_the_quest_difficulty() {
        let tables = CodecTables::parse(&CodecSources {
            itemstatcost: "*ID\tSave Bits\tSave Add\n356\t2\t1\n",
            itemtypes: "Code\tEquiv1\tEquiv2\n",
            weapons: "code\n",
            armor: "code\n",
            misc: "code\tquest\tquestdiffcheck\nqqq\t1\t1\n",
        });
        let bytes = stored(COMPACT, 0, 0, 0, 0)
            .write_code("qqq ")
            .write(3, 2)
            .write(0, 2)
            .bytes;
        let item = read_item(&mut BitReader::new(&bytes), 105, &tables).unwrap();
        assert_eq!(item.quest_difficulty, Some(2));
    }

    #[tag(unit)]
    #[test]
    fn stack_size_depends_on_the_version() {
        // up to 99: never
        let items = read_all(99, &[&rune(99, 0), &rune(99, 1)]);
        assert_eq!(items[0].stack_size, None);
        assert_eq!(items[1].x, 1);
        // the bit after the realm data is only padding
        let one_padding = stored(COMPACT, 0, 0, 0, 0)
            .write_code("r08 ")
            .write(0, 1)
            .write(1, 1)
            .bytes;
        let items = read_all(99, &[&one_padding, &rune(99, 1)]);
        assert_eq!(items[0].stack_size, None);
        assert_eq!(items[1].x, 1);
        // 100 and 101: according to the list of stackable items of these versions
        assert_eq!(read(100, &rune(100, 0)).unwrap().stack_size, Some(1));
        let rune_of_6 = stored(COMPACT, 0, 0, 0, 0)
            .write_code("r08 ")
            .write(0, 1)
            .write(6, 8)
            .bytes;
        assert_eq!(read(101, &rune_of_6).unwrap().stack_size, Some(6));
        let potion = stored(COMPACT, 0, 0, 0, 0)
            .write_code("hp1 ")
            .write(0, 1)
            .bytes;
        let items = read_all(101, &[&potion, &rune(101, 2)]);
        assert_eq!(items[0].stack_size, None);
        assert_eq!(items[1].x, 2);
        // since 102: a bit announces it
        let announced = stored(COMPACT, 0, 0, 0, 0)
            .write_code("hp1 ")
            .write(0, 1)
            .write(1, 1)
            .write(12, 8)
            .bytes;
        assert_eq!(read(102, &announced).unwrap().stack_size, Some(12));
    }

    #[tag(unit)]
    #[test]
    fn wraps_an_error_with_the_code_and_the_position() {
        let unknown = stored(COMPACT, 0, 0, 0, 0)
            .write_code("zzz ")
            .write(0, 2)
            .bytes;
        // 32 bits of flags, 3 of format, 18 of position, 3 × 8 + 2 of code
        assert_eq!(
            read(105, &unknown),
            Err(ReadError::UnreadableItem {
                code: "zzz".to_owned(),
                bit: 79,
                cause: Box::new(ReadError::UnknownItem {
                    code: "zzz".to_owned()
                }),
            })
        );
        // the code stops after « r08 » (72 bits): the final space is missing
        let truncated = &rune(105, 0)[..9];
        assert_eq!(
            read(105, truncated),
            Err(ReadError::UnreadableItem {
                code: String::new(),
                bit: 72,
                cause: Box::new(ReadError::InvalidHuffmanCode),
            })
        );
        // incomplete flags: the error is not wrapped
        assert_eq!(read(105, &[0; 3]), Err(ReadError::EndOfFile { bit: 0 }));
    }

    // ------------------------------------------------------------------ complete items

    const STAT_TERMINATOR: u64 = 511;

    /// Start of a complete item: flags, format, position (stash, 1, 2), code, no socketed
    /// item, identifier 0xCAFE, level 30, quality, without graphic variant nor automatic affix.
    pub(crate) fn complete_item(flags: u32, code: &str, quality: u64) -> BitWriter {
        stored(flags, 0, 1, 2, 4)
            .write_code(&format!("{code:<4}"))
            .write(0, 3)
            .write(0xCAFE, 32)
            .write(30, 7)
            .write(quality, 4)
            .write(0, 1)
            .write(0, 1)
    }

    /// Game tables written for the tests: non-zero `Save Add` where the real tables have 0,
    /// and an item that is both a body part and a player's body part.
    fn test_tables() -> CodecTables {
        CodecTables::parse(&CodecSources {
            itemstatcost: "*ID\tSave Bits\tSave Add\tSave Param Bits\n\
                           17\t9\t0\t\n18\t9\t5\t\n\
                           31\t11\t10\t\n72\t9\t3\t\n73\t8\t2\t\n",
            itemtypes: "Code\tEquiv1\tEquiv2\n\
                        armo\t\t\nbody\t\t\nplay\t\t\nbopl\tbody\tplay\n",
            weapons: "code\n",
            armor: "code\ttype\nqar\tarmo\n",
            misc: "code\ttype\nqbp\tbopl\n",
        })
    }

    #[tag(unit)]
    #[test]
    fn an_item_bought_from_the_player_stops_after_its_code() {
        let flags = FLAG_LOW_QUALITY | FLAG_0X80000 | IDENTIFIED;
        let bought = stored(flags, 0, 0, 0, 4).write_code("hax ").bytes;
        let items = read_all(105, &[&bought, &rune(105, 4)]);
        assert_eq!(
            items[0],
            Item {
                flags: ItemFlags::new(IDENTIFIED),
                code: "hax".to_owned(),
                x: 0,
                page: Some(4),
                quality: QualityData::Inferior { row: None },
                byte_range: 0..bought.len(),
                ..expected_rune(0, 0)
            }
        );
        assert_eq!(items[1], expected_rune(4, bought.len()));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_common_fields_of_a_complete_item() {
        // equipped (mode 1, body location 6); graphic variant (3 bits), automatic affix (11)
        let ring = BitWriter::default()
            .write(u64::from(IDENTIFIED), 32)
            .write(0, 3)
            .write(1, 3)
            .write(6, 4)
            .write(6, 4)
            .write(0, 4)
            .write(0, 3)
            .write_code("rin ")
            .write(0, 3)
            .write(0x1234_5678, 32)
            .write(127, 7)
            .write(2, 4)
            .write(1, 1)
            .write(5, 3)
            .write(1, 1)
            .write(2047, 11)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let items = read_all(105, &[&ring, &rune(105, 3)]);
        assert_eq!(
            items[0],
            Item {
                flags: ItemFlags::new(IDENTIFIED),
                code: "rin".to_owned(),
                mode: Mode::Equipped,
                body_location: 6,
                x: 6,
                page: None,
                level: 127,
                graphic: Some(5),
                auto_affix: Some(2047),
                identifier: Some(0x1234_5678),
                byte_range: 0..ring.len(),
                ..expected_rune(0, 0)
            }
        );
        assert_eq!(items[1], expected_rune(3, ring.len()));
        // level 0: raised to 1, without graphic variant nor automatic affix
        let zero = stored(IDENTIFIED, 0, 0, 0, 4)
            .write_code("rin ")
            .write(0, 3)
            .write(1, 32)
            .write(0, 7)
            .write(2, 4)
            .write(0, 4)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let zero = read(105, &zero).unwrap();
        assert_eq!((zero.level, zero.graphic, zero.auto_affix), (1, None, None));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_data_of_inferior_and_superior_qualities() {
        let cases = [
            (1, QualityData::Inferior { row: Some(3) }),
            (3, QualityData::Superior { row: 3 }),
        ];
        for (bits, data) in cases {
            // 3-bit index; weapon: max durability 10, current 9
            let axe = complete_item(IDENTIFIED, "hax", bits)
                .write(3, 3)
                .write(0, 1)
                .write(10, 8)
                .write(9, 9)
                .write(0, 1)
                .write(STAT_TERMINATOR, 9)
                .write(0, 1)
                .bytes;
            let axe = read(105, &axe).unwrap();
            assert_eq!(axe.quality, data);
            assert_eq!((axe.max_durability, axe.durability), (Some(10), Some(9)));
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_affixes_of_a_magic_item() {
        let amulet = complete_item(IDENTIFIED, "amu", 4)
            .write(705, 11)
            .write(287, 11)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let amulet = read(105, &amulet).unwrap();
        assert_eq!(
            amulet.quality,
            QualityData::Magic {
                prefix: 705,
                suffix: 287
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn a_complete_item_keeps_its_identifier_and_a_compact_one_has_none() {
        // `complete_item` writes the identifier 0xCAFE
        let amulet = complete_item(IDENTIFIED, "amu", 4)
            .write(705, 11)
            .write(287, 11)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        assert_eq!(read(105, &amulet).unwrap().identifier, Some(0xCAFE));
        assert_eq!(read(105, &rune(105, 7)).unwrap().identifier, None);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_12bit_index_of_a_unique() {
        let shako = complete_item(IDENTIFIED, "uap", 7)
            .write(4000, 12)
            .write(0, 1)
            .write(10 + 141, 11)
            .write(20, 8)
            .write(15, 9)
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let shako = read(105, &shako).unwrap();
        assert_eq!(shako.quality, QualityData::Unique { row: 4000 });
        // defense: Save Add of 10 in the game tables
        assert_eq!(shako.defense, Some(141));
        assert_eq!(
            (shako.max_durability, shako.durability),
            (Some(20), Some(15))
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_names_and_affixes_of_rare_and_crafted_qualities() {
        for quality in [6, 8] {
            // two name words, then 3 × (prefix, suffix), each announced by a bit
            let ring = complete_item(IDENTIFIED, "rin", quality)
                .write(158, 8)
                .write(133, 8)
                .write(1, 1)
                .write(417, 11)
                .write(1, 1)
                .write(174, 11)
                .write(0, 1)
                .write(1, 1)
                .write(368, 11)
                .write(1, 1)
                .write(601, 11)
                .write(0, 1)
                .write(0, 2)
                .write(STAT_TERMINATOR, 9)
                .write(0, 1)
                .bytes;
            let ring = read(105, &ring).unwrap();
            let affixes = RareAffixes {
                name: RareName {
                    first: 158,
                    second: 133,
                },
                prefixes: [Some(417), None, Some(601)],
                suffixes: [Some(174), Some(368), None],
            };
            let expected = if quality == 6 {
                QualityData::Rare(affixes)
            } else {
                QualityData::Crafted(affixes)
            };
            assert_eq!(ring.quality, expected);
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_name_of_a_tempered_item() {
        let amulet = complete_item(IDENTIFIED, "amu", 9)
            .write(12, 8)
            .write(34, 8)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let amulet = read(105, &amulet).unwrap();
        assert_eq!(
            amulet.quality,
            QualityData::Tempered(RareName {
                first: 12,
                second: 34
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn an_unknown_quality_has_no_data() {
        // indestructible weapon: max durability 0, no current durability; quantity 4
        let axe = complete_item(IDENTIFIED, "hax", 0)
            .write(0, 1)
            .write(0, 8)
            .write(1, 1)
            .write(4, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let axe = read(105, &axe).unwrap();
        assert_eq!(axe.quality, QualityData::Unknown(0));
        assert_eq!((axe.max_durability, axe.durability), (Some(0), None));
        assert_eq!(axe.quantity, Some(4));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_quality_of_an_item() {
        // ring: no durability, no data for a normal ring; the bits of the data of each quality
        // at zero (rare and crafted: two name words and six absent affixes), then realm and
        // quantity, the bonus mask of a set item, the stats and the stack size
        let cases = [
            (1, 3, Quality::Inferior),
            (2, 0, Quality::Normal),
            (3, 3, Quality::Superior),
            (4, 22, Quality::Magic),
            (5, 12, Quality::Set),
            (6, 22, Quality::Rare),
            (7, 12, Quality::Unique),
            (8, 22, Quality::Crafted),
            (9, 16, Quality::Tempered),
            (0, 0, Quality::Unknown(0)),
            (12, 0, Quality::Unknown(12)),
        ];
        for (bits, data_bits, quality) in cases {
            let mut ring = complete_item(IDENTIFIED, "rin", bits)
                .write(0, data_bits)
                .write(0, 2);
            if quality == Quality::Set {
                ring = ring.write(0, 5);
            }
            let ring = ring.write(STAT_TERMINATOR, 9).write(0, 1).bytes;
            let items = read_all(105, &[&ring, &rune(105, 1)]);
            assert_eq!(items[0].quality.kind(), quality, "{bits}");
            assert_eq!(items[1], expected_rune(1, ring.len()), "{bits}");
        }
    }

    #[tag(unit)]
    #[test]
    fn quality_belong_to_their_quality() {
        let rare = RareAffixes {
            name: RareName {
                first: 1,
                second: 2,
            },
            prefixes: [None; 3],
            suffixes: [None; 3],
        };
        let cases = [
            (QualityData::Inferior { row: None }, Quality::Inferior),
            (QualityData::Normal { charm_affix: None }, Quality::Normal),
            (QualityData::Superior { row: 1 }, Quality::Superior),
            (
                QualityData::Magic {
                    prefix: 1,
                    suffix: 2,
                },
                Quality::Magic,
            ),
            (QualityData::Set { row: 1 }, Quality::Set),
            (QualityData::Rare(rare), Quality::Rare),
            (QualityData::Unique { row: 1 }, Quality::Unique),
            (QualityData::Crafted(rare), Quality::Crafted),
            (QualityData::Tempered(rare.name), Quality::Tempered),
            (QualityData::Unknown(12), Quality::Unknown(12)),
        ];
        for (data, quality) in cases {
            assert_eq!(data.kind(), quality, "{data:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn a_quality_gives_back_its_saved_value() {
        for value in 0..16 {
            assert_eq!(u8::from(Quality::from(value)), value);
        }
    }

    #[tag(unit)]
    #[test]
    fn mode_of_the_saved_value() {
        let modes: Vec<Mode> = (0..8).map(Mode::from).collect();
        assert_eq!(
            modes,
            [
                Mode::Stored,
                Mode::Equipped,
                Mode::Belt,
                Mode::Ground,
                Mode::Cursor,
                Mode::Other(5),
                Mode::Other(6),
                Mode::Other(7)
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_mode_gives_back_its_saved_value() {
        for value in 0..8 {
            assert_eq!(u8::from(Mode::from(value)), value);
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_affix_of_a_normal_charm() {
        let prefix = complete_item(IDENTIFIED, "cm1", 2)
            .write(1, 1)
            .write(300, 11)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let prefix = read(105, &prefix).unwrap();
        assert_eq!(
            prefix.quality,
            QualityData::Normal {
                charm_affix: Some(CharmAffix::Prefix(300))
            }
        );
        let suffix = complete_item(IDENTIFIED, "cm1", 2)
            .write(0, 1)
            .write(400, 11)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let suffix = read(105, &suffix).unwrap();
        assert_eq!(
            suffix.quality,
            QualityData::Normal {
                charm_affix: Some(CharmAffix::Suffix(400))
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn skips_the_bits_specific_to_body_parts_scrolls_and_books() {
        // heart (hrt): 10 bits; scroll (tsc) and tome (tbk): 5 bits; amulet: nothing;
        // then realm (no) and quantity (yes)
        for (code, bits, quantity) in [
            ("hrt", 10, 1_u16),
            ("tsc", 5, 2),
            ("tbk", 5, 3),
            ("amu", 0, 4),
        ] {
            let item = complete_item(IDENTIFIED, code, 2)
                .write((1 << bits) - 1, bits)
                .write(0, 1)
                .write(1, 1)
                .write(u64::from(quantity), 9)
                .write(STAT_TERMINATOR, 9)
                .write(0, 1)
                .bytes;
            assert_eq!(read(105, &item).unwrap().quantity, Some(quantity), "{code}");
        }
        // body part that is also a player's: no specific bits
        let part = complete_item(IDENTIFIED, "qbp", 2)
            .write(0, 1)
            .write(1, 1)
            .write(6, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let part = read_item(&mut BitReader::new(&part), 105, &test_tables());
        assert_eq!(part.unwrap().quantity, Some(6));
    }

    #[tag(unit)]
    #[test]
    fn reads_a_complete_ear_rather_than_a_personalized_name() {
        let flags = IDENTIFIED | FLAG_EAR | FLAG_PERSONALIZED;
        let ear = complete_item(flags, "ear", 2)
            .write(1, 3)
            .write(80, 7)
            .write_8bit_string("Abel")
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let ear = read(105, &ear).unwrap();
        assert_eq!(ear.ear_name.as_deref(), Some("Abel"));
        assert_eq!(ear.ear_level, 80);
        assert_eq!(ear.personalized_name, None);
    }

    #[tag(unit)]
    #[test]
    fn reads_a_7bit_personalized_name_up_to_version_97() {
        let flags = IDENTIFIED | FLAG_PERSONALIZED;
        // the amulet is not stackable; and no stack size in 97 and 98
        let v97 = complete_item(flags, "amu", 2)
            .write_7bit_string("Kashya")
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .bytes;
        let items = read_all(97, &[&v97, &rune(97, 8)]);
        assert_eq!(items[0].personalized_name.as_deref(), Some("Kashya"));
        assert_eq!(items[0].ear_name, None);
        assert_eq!(items[1], expected_rune(8, v97.len()));
        let v98 = complete_item(flags, "amu", 2)
            .write_8bit_string("Akara")
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .bytes;
        assert_eq!(
            read(98, &v98).unwrap().personalized_name.as_deref(),
            Some("Akara")
        );
    }

    #[tag(unit)]
    #[test]
    fn skips_the_realm_data_of_a_complete_item() {
        let amulet = complete_item(IDENTIFIED, "amu", 2)
            .write(1, 1)
            .write(0xFFFF_FFFF, 32)
            .write(0xFFFF_FFFF, 32)
            .write(0xFFFF_FFFF, 32)
            .write(0xFFFF_FFFF, 32)
            .write(1, 1)
            .write(5, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        assert_eq!(read(105, &amulet).unwrap().quantity, Some(5));
    }

    #[tag(unit)]
    #[test]
    fn subtracts_save_add_from_defense_and_durability() {
        // test armor: defense 60 - 10, max durability 12 - 2, current 8 - 3
        let armor = complete_item(IDENTIFIED, "qar", 2)
            .write(0, 1)
            .write(60, 11)
            .write(12, 8)
            .write(8, 9)
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let armor = read_item(&mut BitReader::new(&armor), 105, &test_tables());
        let armor = armor.unwrap();
        assert_eq!(armor.defense, Some(50));
        assert_eq!(
            (armor.max_durability, armor.durability),
            (Some(10), Some(5))
        );
    }

    #[tag(unit)]
    #[test]
    fn skips_the_gold_amount_of_a_complete_item() {
        // small amount, final bit; quantity 7; no stats
        let gold = complete_item(IDENTIFIED, "gld", 2)
            .write(0, 1)
            .write(0, 1)
            .write(0x800, 12)
            .write(0, 1)
            .write(1, 1)
            .write(7, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let gold = read(105, &gold).unwrap();
        assert_eq!(gold.quantity, Some(7));
        assert_eq!(gold.stats, []);
    }

    #[tag(unit)]
    #[test]
    fn quantity_has_a_presence_bit_since_version_105() {
        // tome: 5 book-specific bits, realm, then 9 bits (stackable) up to 104
        for version in [103, 104] {
            let tome = complete_item(IDENTIFIED, "tbk", 2)
                .write(0, 5)
                .write(0, 1)
                .write(20, 9)
                .write(STAT_TERMINATOR, 9)
                .write(0, 1)
                .bytes;
            assert_eq!(
                read(version, &tome).unwrap().quantity,
                Some(20),
                "v{version}"
            );
        }
        // non-stackable item before 105: no quantity
        let amulet = complete_item(IDENTIFIED, "amu", 2)
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let items = read_all(104, &[&amulet, &rune(104, 2)]);
        assert_eq!(items[0].quantity, None);
        assert_eq!(items[1], expected_rune(2, amulet.len()));
        // 105: a bit announces the quantity
        let tome = complete_item(IDENTIFIED, "tbk", 2)
            .write(0, 5)
            .write(0, 1)
            .write(1, 1)
            .write(20, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        assert_eq!(read(105, &tome).unwrap().quantity, Some(20));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_number_of_sockets() {
        let amulet = complete_item(IDENTIFIED | FLAG_SOCKETED, "amu", 2)
            .write(0, 2)
            .write(3, 4)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let amulet = read(105, &amulet).unwrap();
        assert_eq!(amulet.total_sockets, 3);
        assert_eq!(amulet.filled_sockets, 0);
    }

    #[tag(unit)]
    #[test]
    fn reads_the_stat_list() {
        // strength: Save Add of 32; single skill (107): 9-bit layer, 3-bit value
        let amulet = complete_item(IDENTIFIED, "amu", 2)
            .write(0, 2)
            .write(0, 9)
            .write(42, 8)
            .write(107, 9)
            .write(379, 9)
            .write(3, 3)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let items = read_all(105, &[&amulet, &rune(105, 1)]);
        assert_eq!(
            items[0].stats,
            [
                ItemStat {
                    id: 0,
                    layer: 0,
                    value: 10
                },
                ItemStat {
                    id: 107,
                    layer: 379,
                    value: 3
                },
            ]
        );
        assert_eq!(items[1], expected_rune(1, amulet.len()));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_stack_size_of_a_complete_item() {
        let amulet = complete_item(IDENTIFIED, "amu", 2)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(1, 1)
            .write(9, 8)
            .bytes;
        assert_eq!(read(105, &amulet).unwrap().stack_size, Some(9));
    }

    #[tag(unit)]
    #[test]
    fn wraps_an_error_of_a_complete_item() {
        // unknown code: looked up after the level, the quality and the two optional bits
        let unknown = complete_item(IDENTIFIED, "zzz", 2).write(0, 32).bytes;
        assert_eq!(
            read(105, &unknown),
            Err(ReadError::UnreadableItem {
                code: "zzz".to_owned(),
                bit: 127,
                cause: Box::new(ReadError::UnknownItem {
                    code: "zzz".to_owned()
                }),
            })
        );
        // unknown stat: 32 + 3 + 18 + 17 (« amu ») + 48, realm, quantity, 9 bits
        let amulet = complete_item(IDENTIFIED, "amu", 2)
            .write(0, 2)
            .write(400, 9)
            .write(0, 32)
            .bytes;
        assert_eq!(
            read(105, &amulet),
            Err(ReadError::UnreadableItem {
                code: "amu".to_owned(),
                bit: 129,
                cause: Box::new(ReadError::UnknownStat { id: 400 }),
            })
        );
    }

    // ------------------------------------------------------------- lists and socketed items

    fn stat(id: i32, layer: i32, value: i32) -> ItemStat {
        ItemStat { id, layer, value }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_paired_stats() {
        let amulet = complete_item(IDENTIFIED, "amu", 2)
            .write(0, 2)
            .write(54, 9)
            .write(5, 8)
            .write(9, 9)
            .write(75, 8)
            .write(57, 9)
            .write(100, 10)
            .write(200, 10)
            .write(50, 9)
            .write(50, 9)
            .write(1, 6)
            .write(40, 10)
            .write(52, 9)
            .write(3, 8)
            .write(7, 9)
            .write(17, 9)
            .write(60, 9)
            .write(61, 9)
            .write(48, 9)
            .write(2, 8)
            .write(4, 9)
            .write(107, 9)
            .write(379, 9)
            .write(3, 3)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let items = read_all(105, &[&amulet, &rune(105, 1)]);
        assert_eq!(
            items[0].stats,
            [
                stat(54, 0, 5),
                stat(55, 0, 9),
                stat(56, 0, 75),
                stat(57, 0, 100),
                stat(58, 0, 200),
                stat(59, 0, 50),
                stat(50, 0, 1),
                stat(51, 0, 40),
                stat(52, 0, 3),
                stat(53, 0, 7),
                stat(17, 0, 60),
                stat(18, 0, 61),
                stat(48, 0, 2),
                stat(49, 0, 4),
                stat(107, 379, 3),
            ]
        );
        assert_eq!(items[1], expected_rune(1, amulet.len()));
    }

    #[tag(unit)]
    #[test]
    fn subtracts_save_add_from_the_paired_stat() {
        // test armor: defense, max durability 0; 17 (Save Add 0) and its counterpart 18 (5)
        let armor = complete_item(IDENTIFIED, "qar", 2)
            .write(0, 1)
            .write(60, 11)
            .write(0, 8)
            .write(0, 1)
            .write(17, 9)
            .write(40, 9)
            .write(45, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let armor = read_item(&mut BitReader::new(&armor), 105, &test_tables());
        assert_eq!(armor.unwrap().stats, [stat(17, 0, 40), stat(18, 0, 40)]);
    }

    #[tag(unit)]
    #[test]
    fn reads_one_bonus_list_per_mask_bit_of_a_set_item() {
        // 12-bit index; sockets (4 bits); mask 0b10101: lists of bits 0, 2 and 4, from least
        // to most significant; strength, dexterity and vitality have a Save Add of 32
        let amulet = complete_item(IDENTIFIED | FLAG_SOCKETED, "amu", 5)
            .write(60, 12)
            .write(0, 2)
            .write(3, 4)
            .write(0b10101, 5)
            .write(0, 9)
            .write(42, 8)
            .write(STAT_TERMINATOR, 9)
            .write(2, 9)
            .write(37, 7)
            .write(STAT_TERMINATOR, 9)
            .write(3, 9)
            .write(40, 7)
            .write(STAT_TERMINATOR, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes;
        let items = read_all(105, &[&amulet, &rune(105, 2)]);
        assert_eq!(items[1], expected_rune(2, amulet.len()));
        let amulet = &items[0];
        assert_eq!(amulet.quality, QualityData::Set { row: 60 });
        assert_eq!((amulet.total_sockets, amulet.filled_sockets), (3, 0));
        assert_eq!(amulet.stats, [stat(0, 0, 10)]);
        assert_eq!(
            amulet.set_bonus_stats,
            [vec![stat(2, 0, 5)], vec![stat(3, 0, 8)], vec![]]
        );
        assert_eq!(amulet.set_bonus_mask, 0b10101);
    }

    /// Crystal Sword (crs) with a runeword: identifier, durability 20 / 18, 2 sockets,
    /// runeword list, and `socketed` announced socketed items.
    fn runeword_sword(socketed: u64) -> Vec<u8> {
        stored(IDENTIFIED | FLAG_SOCKETED | FLAG_RUNEWORD, 0, 0, 0, 4)
            .write_code("crs ")
            .write(socketed, 3)
            .write(1, 32)
            .write(40, 7)
            .write(2, 4)
            .write(0, 2)
            .write(20523, 16)
            .write(0, 1)
            .write(20, 8)
            .write(18, 9)
            .write(0, 1)
            .write(2, 4)
            .write(STAT_TERMINATOR, 9)
            .write(17, 9)
            .write(100, 9)
            .write(101, 9)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes
    }

    #[tag(unit)]
    #[test]
    fn reads_a_runeword_and_its_socketed_items() {
        // the sequence holds two items: the sword (followed by its two socketed items) and a rune
        let sword_alone = runeword_sword(2);
        let sword_bytes = [sword_alone.clone(), rune(105, 0), rune(105, 1)].concat();
        let items = read_all(105, &[&sword_bytes, &rune(105, 9)]);
        assert_eq!(items.len(), 2);
        let sword = &items[0];
        assert_eq!(sword.runeword_id, Some(20523));
        assert_eq!(
            (sword.max_durability, sword.durability),
            (Some(20), Some(18))
        );
        assert_eq!(sword.stats, []);
        assert_eq!(sword.runeword_stats, [stat(17, 0, 100), stat(18, 0, 101)]);
        assert_eq!((sword.total_sockets, sword.filled_sockets), (2, 2));
        assert_eq!(
            sword.socketed,
            [
                expected_rune(0, sword_alone.len()),
                expected_rune(1, sword_alone.len() + RUNE_SIZE)
            ]
        );
        assert_eq!(items[1], expected_rune(9, sword_bytes.len()));
    }

    /// Jewel in column 3, complete, announcing one socketed item of its own.
    fn jewel_with_one_socketed_item() -> Vec<u8> {
        stored(IDENTIFIED, 0, 3, 0, 0)
            .write_code("jew ")
            .write(1, 3)
            .write(0, 32)
            .write(10, 7)
            .write(2, 4)
            .write(0, 4)
            .write(STAT_TERMINATOR, 9)
            .write(0, 1)
            .bytes
    }

    #[tag(unit)]
    #[test]
    fn reads_nested_socketed_items() {
        // a complete socketed item that has a socketed item itself
        let socketed_item = jewel_with_one_socketed_item();
        let sword = [runeword_sword(1), socketed_item, rune(105, 5)].concat();
        let items = read_all(105, &[&sword, &rune(105, 6)]);
        let socketed_item = &items[0].socketed[0];
        assert_eq!((socketed_item.code.as_str(), socketed_item.x), ("jew", 3));
        assert_eq!(socketed_item.filled_sockets, 1);
        assert_eq!(
            socketed_item.socketed,
            [expected_rune(5, sword.len() - RUNE_SIZE)]
        );
        assert_eq!(items[1], expected_rune(6, sword.len()));
    }

    #[tag(unit)]
    #[test]
    fn each_item_records_its_byte_range_socketed_items_included() {
        // three bytes before the items: the ranges are positions in the whole data
        let prefix = [0xAA, 0xBB, 0xCC];
        let (sword, jewel, rune_5, rune_6) = (
            runeword_sword(1),
            jewel_with_one_socketed_item(),
            rune(105, 5),
            rune(105, 6),
        );
        let bytes = [&prefix[..], &sword, &jewel, &rune_5, &rune_6].concat();
        let mut reader = BitReader::new(&bytes);
        reader.set_byte_position(prefix.len());
        let tables = CodecTables::for_version(105);
        let first = read_item(&mut reader, 105, tables).unwrap();
        let second = read_item(&mut reader, 105, tables).unwrap();

        let sword_start = prefix.len();
        let jewel_start = sword_start + sword.len();
        let rune_5_start = jewel_start + jewel.len();
        let second_start = rune_5_start + rune_5.len();
        // the sword covers its socketed jewel and the rune socketed in that jewel
        assert_eq!(first.byte_range, sword_start..second_start);
        assert_eq!(first.socketed[0].byte_range, jewel_start..second_start);
        assert_eq!(
            first.socketed[0].socketed[0].byte_range,
            rune_5_start..second_start
        );
        assert_eq!(second.byte_range, second_start..bytes.len());
    }

    #[tag(unit)]
    #[test]
    fn the_error_of_a_socketed_item_is_wrapped_only_once() {
        let sword = runeword_sword(1);
        let socketed_start = sword.len() as u64 * 8;
        let unknown = stored(COMPACT, 0, 0, 0, 0)
            .write_code("zzz ")
            .write(0, 2)
            .bytes;
        let bytes = [sword, unknown].concat();
        assert_eq!(
            read(105, &bytes),
            Err(ReadError::UnreadableItem {
                code: "zzz".to_owned(),
                bit: socketed_start + 79,
                cause: Box::new(ReadError::UnknownItem {
                    code: "zzz".to_owned()
                }),
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn skips_the_chronicles() {
        // compact: 16 bits then one 64-bit entry; then the stack size (9)
        let flags = IDENTIFIED | FLAG_CHRONICLE | FLAG_COMPACT_CHRONICLE;
        let compact_one = complete_item(flags, "amu", 2)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0xFFFF, 16)
            .write(0, 64)
            .write(1, 1)
            .write(9, 8)
            .bytes;
        assert_eq!(read(105, &compact_one).unwrap().stack_size, Some(9));
        // full: 16 + 32 bits, 4-bit entry count (9 brought down to 8), 8 × 64 bits
        let mut full = complete_item(IDENTIFIED | FLAG_CHRONICLE, "amu", 2)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 16)
            .write(0, 32)
            .write(9, 4);
        for _ in 0..8 {
            full = full.write(0, 64);
        }
        let full = full.write(1, 1).write(11, 8).bytes;
        assert_eq!(read(105, &full).unwrap().stack_size, Some(11));
        // fewer than 8 entries: 2
        let two = complete_item(IDENTIFIED | FLAG_CHRONICLE, "amu", 2)
            .write(0, 2)
            .write(STAT_TERMINATOR, 9)
            .write(0, 16)
            .write(0, 32)
            .write(2, 4)
            .write(0, 64)
            .write(0, 64)
            .write(1, 1)
            .write(12, 8)
            .bytes;
        assert_eq!(read(105, &two).unwrap().stack_size, Some(12));
        // version 100: chronicle read; the amulet is not in the stackable list
        let v100 = complete_item(flags, "amu", 2)
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .write(0, 16)
            .write(0, 64)
            .bytes;
        assert_eq!(
            read_all(100, &[&v100, &rune(100, 4)])[1],
            Item {
                stack_size: Some(1),
                byte_range: v100.len()..v100.len() + rune(100, 4).len(),
                ..expected_rune(4, 0)
            }
        );
    }

    /// Checks that `is_set` answers for the bit `flag` alone, whatever the other bits.
    fn assert_flag(flag: u32, is_set: fn(ItemFlags) -> bool) {
        assert!(is_set(ItemFlags::new(flag)), "{flag:#x}");
        assert!(!is_set(ItemFlags::new(!flag)), "{flag:#x}");
    }

    #[tag(unit)]
    #[test]
    fn the_flags_keep_their_saved_bits() {
        assert_eq!(ItemFlags::new(0x8421_0010).bits(), 0x8421_0010);
    }

    #[tag(unit)]
    #[test]
    fn the_identified_flag() {
        assert_flag(IDENTIFIED, ItemFlags::is_identified);
    }

    #[tag(unit)]
    #[test]
    fn the_ethereal_flag() {
        assert_flag(FLAG_ETHEREAL, ItemFlags::is_ethereal);
    }

    #[tag(unit)]
    #[test]
    fn the_compact_flag() {
        assert_flag(FLAG_COMPACT, ItemFlags::is_compact);
    }

    #[tag(unit)]
    #[test]
    fn the_ear_flag() {
        assert_flag(FLAG_EAR, ItemFlags::is_ear);
    }

    #[tag(unit)]
    #[test]
    fn the_socketed_flag() {
        assert_flag(FLAG_SOCKETED, ItemFlags::is_socketed);
    }

    #[tag(unit)]
    #[test]
    fn the_personalized_flag() {
        assert_flag(FLAG_PERSONALIZED, ItemFlags::is_personalized);
    }

    #[tag(unit)]
    #[test]
    fn the_runeword_flag() {
        assert_flag(FLAG_RUNEWORD, ItemFlags::is_runeword);
    }

    #[tag(unit)]
    #[test]
    fn the_chronicle_flag() {
        assert_flag(FLAG_CHRONICLE, ItemFlags::has_chronicle);
    }

    #[tag(unit)]
    #[test]
    fn the_compact_chronicle_flag() {
        assert_flag(FLAG_COMPACT_CHRONICLE, ItemFlags::has_compact_chronicle);
    }

    #[tag(unit)]
    #[test]
    fn no_chronicle_up_to_version_99() {
        let amulet = complete_item(IDENTIFIED | FLAG_CHRONICLE, "amu", 2)
            .write(0, 1)
            .write(STAT_TERMINATOR, 9)
            .bytes;
        let items = read_all(99, &[&amulet, &rune(99, 3)]);
        assert_eq!(items[1], expected_rune(3, amulet.len()));
    }

    #[tag(unit)]
    #[test]
    fn reads_an_item_list_after_its_marker_and_count() {
        let bytes = [
            BitWriter::default().write(0x4D4A, 16).write(2, 16).bytes,
            rune(105, 1),
            rune(105, 2),
        ]
        .concat();
        let mut reader = BitReader::new(&bytes);
        assert_eq!(
            read_item_list(&mut reader, 105, CodecTables::for_version(105)),
            Ok((
                vec![
                    expected_rune(1, LIST_HEADER_SIZE),
                    expected_rune(2, LIST_HEADER_SIZE + RUNE_SIZE)
                ],
                rune_list_span(2, 2)
            ))
        );
        assert_eq!(reader.bits_remaining(), 0);
    }

    #[tag(unit)]
    #[test]
    fn refuses_an_item_list_without_its_marker() {
        let bytes = BitWriter::default().write(0x4E4A, 16).write(0, 16).bytes;
        assert_eq!(
            read_item_list(
                &mut BitReader::new(&bytes),
                105,
                CodecTables::for_version(105)
            ),
            Err(ReadError::ItemListExpected { found: 0x4E4A })
        );
    }
}
