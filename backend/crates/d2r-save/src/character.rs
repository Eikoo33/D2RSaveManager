//! Reading of the character files (`.d2s`, versions 97 to 105).

use d2r_game_data::save_codec::CodecTables;

use crate::bit_reader::BitReader;
use crate::codec_tables::stat_of;
use crate::error::{ReadError, Section};
use crate::item::{ITEM_LIST_MARKER, Item, ItemListSpan, Mode, read_item, read_item_list};
use crate::weapon_set::WeaponSet;

/// Signature at the start of a save (and of each tab of a shared stash).
pub(crate) const SIGNATURE: u32 = 0xAA55_AA55;

/// First supported save format version.
const FIRST_VERSION: u32 = 97;

/// Character flag: hardcore.
const FLAG_HARDCORE: u32 = 0x04;
/// Character flag: the character has died.
const FLAG_DIED: u32 = 0x08;
/// Character flag: Lord of Destruction (before version 104).
const FLAG_EXPANSION: u32 = 0x20;
/// Character flag: ladder.
const FLAG_LADDER: u32 = 0x40;

/// Marker of the quests section, `Woo!`.
const QUESTS_MARKER: u32 = 0x216F_6F57;
/// Bytes of the quests section after its marker and before the quest data: version and size.
const QUESTS_HEADER_SIZE: usize = 6;
/// Bytes of the quest data of a difficulty (Normal, Nightmare, Hell, in this order).
const QUESTS_PER_DIFFICULTY: usize = 96;
/// Index of the "Prison of Ice" quest (Anya, act V quest 3) among the quests of a difficulty.
const PRISON_OF_ICE: usize = 23;
/// Bit of the "Prison of Ice" quest word set once the scroll of resistance is read.
const SCROLL_OF_RESISTANCE_READ: u16 = 1 << 7;
/// Number of quests of a difficulty (six per act, three in act IV).
pub const QUEST_COUNT: usize = 27;
/// Byte offsets of the quest words (little-endian, 16 bits) in the quest data of a
/// difficulty, in the order of the game: act I 1 to 6, act II 1 to 6, act III 1 to 6,
/// act IV 1 to 3, act V 1 to 6 (source: dschu012/d2s, `src/d2/versions/default_header.ts`).
const QUEST_OFFSETS: [usize; QUEST_COUNT] = [
    2, 4, 6, 8, 10, 12, 18, 20, 22, 24, 26, 28, 34, 36, 38, 40, 42, 44, 50, 52, 54, 70, 72, 74, 76,
    78, 80,
];
/// Marker of the waypoints section, `WS`.
const WAYPOINTS_MARKER: u32 = 0x5357;
/// Bytes of the waypoints section after its marker and before the waypoint data.
const WAYPOINTS_HEADER_SIZE: usize = 6;
/// Bytes of the waypoint data of a difficulty (Normal, Nightmare, Hell, in this order).
const WAYPOINTS_PER_DIFFICULTY: usize = 24;
/// Bytes of the waypoint data of a difficulty before its waypoint field.
const WAYPOINT_FIELD_OFFSET: usize = 2;
/// Number of waypoints of a difficulty: bits of the waypoint field, least significant bit
/// of its first byte first, from the Rogue Encampment (0) to the Worldstone Keep Level 2 (38)
/// (source: dschu012/d2s, `src/d2/versions/default_header.ts`).
pub const WAYPOINT_COUNT: usize = 39;
/// Number of skills of a class, and of bytes kept from the skills section: the points
/// invested in each skill of the class, in the order of its skills in `skills.txt` (by
/// `*Id`).
pub const CLASS_SKILL_COUNT: usize = 30;
/// Marker of the NPCs section.
const NPCS_MARKER: u32 = 0x7701;
/// Marker of the stats section, `gf`.
const STATS_MARKER: u32 = 0x6667;
/// Marker of the skills section, `if`.
const SKILLS_MARKER: u32 = 0x6669;
/// Bit of the mercenary flags set when it is dead.
const MERCENARY_DEAD: u32 = 0x0001_0000;

/// Marker of the mercenary section, `jf`.
const MERCENARY_MARKER: u32 = 0x666A;
/// Marker of the golem section, `kf`.
const GOLEM_MARKER: u32 = 0x666B;

/// Stat of the base strength (`strength`, `*ID` 0 of `itemstatcost.txt`).
const STAT_STRENGTH: u32 = 0;
/// Stat of the base energy (`energy`, `*ID` 1).
const STAT_ENERGY: u32 = 1;
/// Stat of the base dexterity (`dexterity`, `*ID` 2 of `itemstatcost.txt`).
const STAT_DEXTERITY: u32 = 2;
/// Stat of the base vitality (`vitality`, `*ID` 3).
const STAT_VITALITY: u32 = 3;
/// Stat of the unused stat points (`statpts`, `*ID` 4).
const STAT_UNUSED_STAT_POINTS: u32 = 4;
/// Stat of the unused skill points (`newskills`, `*ID` 5).
const STAT_UNUSED_SKILL_POINTS: u32 = 5;
/// Stat of the maximum life (`maxhp`, `*ID` 7), fixed point.
const STAT_MAX_LIFE: u32 = 7;
/// Stat of the maximum mana (`maxmana`, `*ID` 9), fixed point.
const STAT_MAX_MANA: u32 = 9;
/// Stat of the maximum stamina (`maxstamina`, `*ID` 11), fixed point.
const STAT_MAX_STAMINA: u32 = 11;
/// Stat of the experience (`experience`, `*ID` 13).
const STAT_EXPERIENCE: u32 = 13;
/// Stat of the gold carried.
const STAT_GOLD: u32 = 14;
/// Stat of the gold in the personal stash.
const STAT_STASH_GOLD: u32 = 15;
/// A point of life, mana or stamina as the save keeps it: in 256ths (8 bits of fraction).
pub const FIXED_POINT: u32 = 1 << 8;

/// Skills of the two skill buttons of the game, for one weapon set: `*Id` of `skills.txt`, as
/// the save keeps them (0 is Attack).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SkillButtons {
    /// Skill of the left button.
    pub left: u32,
    /// Skill of the right button.
    pub right: u32,
}

/// Character read from a `.d2s` file.
#[derive(Clone, Debug, PartialEq)]
pub struct Character {
    /// Save format version.
    pub version: u32,
    /// Character name.
    pub name: String,
    /// Class identifier.
    pub class_id: u8,
    /// Character level.
    pub level: u8,
    /// Hardcore character.
    pub hardcore: bool,
    /// The character has died.
    pub dead: bool,
    /// Lord of Destruction (or later) character.
    pub expansion: bool,
    /// Ladder character.
    pub ladder: bool,
    /// 1 classic, 2 Lord of Destruction, 3 Reign of the Warlock.
    pub game_version: u8,
    /// Date of the last save, in seconds since 1970.
    pub last_save_time: u32,
    /// The weapon set, a tab of the game, in hand at the last save.
    pub weapon_set_in_hand: WeaponSet,
    /// Skill buttons of weapon set I, then of weapon set II: the tabs of the game. The file starts
    /// with those of the set in hand.
    pub skill_buttons: [SkillButtons; 2],
    /// Base strength: the points the character has, without the bonuses of its items.
    pub strength: u32,
    /// Base dexterity: the points the character has, without the bonuses of its items.
    pub dexterity: u32,
    /// Base energy: the points the character has, without the bonuses of its items.
    pub energy: u32,
    /// Base vitality: the points the character has, without the bonuses of its items.
    pub vitality: u32,
    /// Stat points not spent yet.
    pub unused_stat_points: u32,
    /// Skill points not spent yet.
    pub unused_skill_points: u32,
    /// Points invested in each skill of the class (hard points, without the bonuses of the
    /// items), in the order of the skills of the class in `skills.txt` (by `*Id`).
    pub skills: [u8; CLASS_SKILL_COUNT],
    /// Maximum life without the bonuses of the items, in 256ths of a point ([`FIXED_POINT`]).
    /// The game shows the whole part, but keeps the fraction in its computations.
    pub max_life: u32,
    /// Maximum mana without the bonuses of the items, in 256ths of a point.
    pub max_mana: u32,
    /// Maximum stamina without the bonuses of the items, in 256ths of a point.
    pub max_stamina: u32,
    /// Experience of the character.
    pub experience: u32,
    /// Gold carried.
    pub gold: u32,
    /// Gold in the personal stash.
    pub stash_gold: u32,
    /// The character has a mercenary (seed, name or experience not zero).
    pub has_mercenary: bool,
    /// Type of the mercenary (its row identifier in the game table `hireling.txt`); none
    /// without a mercenary.
    pub mercenary_type: Option<u16>,
    /// Experience of the mercenary (its level follows from it and from its type); none
    /// without a mercenary.
    pub mercenary_experience: Option<u32>,
    /// Name number of the mercenary, from the first name of its type (`NameFirst` of
    /// `hireling.txt`); none without a mercenary.
    pub mercenary_name: Option<u16>,
    /// The mercenary is dead; none without a mercenary.
    pub mercenary_dead: Option<bool>,
    /// Anya's scroll of resistance read, in Normal, Nightmare and Hell (quest "Prison of
    /// Ice", act 5).
    pub anya_scrolls: [bool; 3],
    /// Quest words, by difficulty (Normal, Nightmare, Hell) then quest, in the order of the
    /// game: act I quests 1 to 6, act II 1 to 6, act III 1 to 6, act IV 1 to 3, act V 1 to 6.
    pub quests: [[u16; QUEST_COUNT]; 3],
    /// Active waypoints, by difficulty (Normal, Nightmare, Hell) then waypoint, from the
    /// Rogue Encampment (0) to the Worldstone Keep Level 2 (38).
    pub waypoints: [[bool; WAYPOINT_COUNT]; 3],
    /// Items of the character. The hands of its equipped items are numbered by tab of the game,
    /// whichever was in hand ([`weapon_set`](crate::weapon_set)).
    pub items: Vec<Item>,
    /// Where the item list of the character lies; none if it could not be read entirely.
    pub item_list: Option<ItemListSpan>,
    /// Items of the corpses, on the slots of the file.
    pub corpse_items: Vec<Item>,
    /// Items of the mercenary: it has one weapon set, its hands are always the slots 4 and 5.
    pub merc_items: Vec<Item>,
    /// Where the item list of the mercenary lies; none if the file has none (classic
    /// character, no mercenary) or if it could not be read entirely.
    pub merc_item_list: Option<ItemListSpan>,
    /// Item of the golem.
    pub golem_items: Vec<Item>,
    /// Error that stopped the reading of the items; the lists read before it are kept, the list
    /// being read when it occurred is lost whole (none of its items is kept).
    pub item_error: Option<ReadError>,
}

/// Empty character: every field zero, false, empty or absent (written by hand, the standard
/// library giving no default to an array of more than 32 elements, such as the waypoints).
impl Default for Character {
    fn default() -> Character {
        Character {
            version: Default::default(),
            name: Default::default(),
            class_id: Default::default(),
            level: Default::default(),
            hardcore: Default::default(),
            dead: Default::default(),
            expansion: Default::default(),
            ladder: Default::default(),
            game_version: Default::default(),
            last_save_time: Default::default(),
            weapon_set_in_hand: Default::default(),
            skill_buttons: Default::default(),
            strength: Default::default(),
            dexterity: Default::default(),
            energy: Default::default(),
            vitality: Default::default(),
            unused_stat_points: Default::default(),
            unused_skill_points: Default::default(),
            skills: Default::default(),
            max_life: Default::default(),
            max_mana: Default::default(),
            max_stamina: Default::default(),
            experience: Default::default(),
            gold: Default::default(),
            stash_gold: Default::default(),
            has_mercenary: Default::default(),
            mercenary_type: Default::default(),
            mercenary_experience: Default::default(),
            mercenary_name: Default::default(),
            mercenary_dead: Default::default(),
            anya_scrolls: Default::default(),
            quests: Default::default(),
            waypoints: [[false; WAYPOINT_COUNT]; 3],
            items: Default::default(),
            item_list: Default::default(),
            corpse_items: Default::default(),
            merc_items: Default::default(),
            merc_item_list: Default::default(),
            golem_items: Default::default(),
            item_error: Default::default(),
        }
    }
}

/// Reads a `.d2s` file, with the codec tables of its version.
pub fn read_d2s(bytes: &[u8]) -> Result<Character, ReadError> {
    let mut reader = BitReader::new(bytes);
    let mut character = read_before_items(&mut reader)?;
    let version = character.version;
    let tables = CodecTables::for_version(version);
    character.item_error = read_items(&mut reader, &mut character, version, tables).err();
    Ok(character)
}

/// Reads a `.d2s` file up to its items, which are left empty: what [`read_d2s`] reads before
/// them (the header, the flags, the game version, the quests, the waypoints, the statistics and
/// the skills), refused exactly when [`read_d2s`] refuses the file, without the cost of the
/// items.
pub fn read_d2s_without_items(bytes: &[u8]) -> Result<Character, ReadError> {
    read_before_items(&mut BitReader::new(bytes))
}

/// Reads what comes before the items, leaving `reader` at the start of the item list.
fn read_before_items(reader: &mut BitReader<'_>) -> Result<Character, ReadError> {
    let signature = reader.read_u32()?;
    if signature != SIGNATURE {
        return Err(ReadError::InvalidSignature { found: signature });
    }
    let version = reader.read_u32()?;
    if version < FIRST_VERSION {
        return Err(ReadError::UnsupportedVersion { version });
    }
    let tables = CodecTables::for_version(version);
    // size, checksum
    reader.read_u32()?;
    reader.read_u32()?;
    let mut character = Character {
        version,
        ..Character::default()
    };
    let skill_count = read_character_section(reader, &mut character, version)?;
    read_quests(reader, &mut character)?;
    read_waypoints(reader, &mut character)?;
    skip_npcs(reader)?;
    read_stats(reader, &mut character, tables)?;
    read_skills(reader, &mut character, skill_count)?;
    Ok(character)
}

/// Item lists of the character, of the corpses, of the mercenary and of the golem; the
/// lists read before an error are kept.
fn read_items(
    reader: &mut BitReader<'_>,
    character: &mut Character,
    version: u32,
    tables: &CodecTables,
) -> Result<(), ReadError> {
    let (mut items, span) = read_item_list(reader, version, tables)?;
    for item in items.iter_mut().filter(|item| item.mode == Mode::Equipped) {
        item.body_location = character
            .weapon_set_in_hand
            .exchange_hands(item.body_location);
    }
    character.items = items;
    character.item_list = Some(span);
    expect_marker(reader, 16, u32::from(ITEM_LIST_MARKER), Section::Corpses)?;
    let corpse_count = reader.read_u16()?;
    for _ in 0..corpse_count {
        reader.skip_bytes(12);
        character
            .corpse_items
            .extend(read_item_list(reader, version, tables)?.0);
    }
    if character.expansion {
        expect_marker(reader, 16, MERCENARY_MARKER, Section::Mercenary)?;
        if character.has_mercenary {
            let (items, span) = read_item_list(reader, version, tables)?;
            character.merc_items = items;
            character.merc_item_list = Some(span);
        }
        // the flag is only read after the marker
        if u32::from(reader.read_u16()?) == GOLEM_MARKER && reader.read_u8()? != 0 {
            character
                .golem_items
                .push(read_item(reader, version, tables)?);
        }
    }
    Ok(())
}

/// Reads the marker of the section, of `bits` bits; another value means the section is
/// missing.
fn expect_marker(
    reader: &mut BitReader<'_>,
    bits: u32,
    marker: u32,
    section: Section,
) -> Result<(), ReadError> {
    if reader.read_bits(bits)? == marker {
        Ok(())
    } else {
        Err(ReadError::MissingSection { section })
    }
}

/// Character section; returns the number of skill bytes.
fn read_character_section(
    reader: &mut BitReader<'_>,
    character: &mut Character,
    version: u32,
) -> Result<usize, ReadError> {
    character.weapon_set_in_hand = WeaponSet::in_hand(reader.read_u32()?);
    let legacy_name = if version < 104 {
        reader.read_fixed_string(16)?
    } else {
        String::new()
    };
    let flags = reader.read_u32()?;
    character.class_id = reader.read_u8()?;
    // stat count
    reader.read_u8()?;
    let skill_count = reader.read_u8()?;
    character.level = reader.read_u8()?;
    // creation
    reader.read_u32()?;
    character.last_save_time = reader.read_u32()?;
    // play time
    reader.read_u32()?;
    // hotkeys
    reader.skip_bytes(16 * 4);
    for buttons in &mut character.skill_buttons {
        buttons.left = reader.read_u32()?;
        buttons.right = reader.read_u32()?;
    }
    // the file starts with the pair of the set in hand
    if character.weapon_set_in_hand == WeaponSet::Second {
        character.skill_buttons.reverse();
    }
    // appearance, town per difficulty, map seed
    reader.skip_bytes(16 + 16 + 3 + 4);
    // mercenary: dead flag, seed, name, type, experience
    let merc_flags = reader.read_u32()?;
    let merc_seed = reader.read_u32()?;
    let merc_name = reader.read_u16()?;
    let merc_type = reader.read_u16()?;
    let merc_xp = reader.read_u32()?;
    character.has_mercenary = merc_seed != 0 || merc_name != 0 || merc_xp != 0;
    character.mercenary_type = character.has_mercenary.then_some(merc_type);
    character.mercenary_experience = character.has_mercenary.then_some(merc_xp);
    character.mercenary_name = character.has_mercenary.then_some(merc_name);
    character.mercenary_dead = character
        .has_mercenary
        .then_some(merc_flags & MERCENARY_DEAD != 0);
    // preview (character selection)
    let preview_name = if version >= 104 {
        reader.skip_bytes(6 * 8 + 6 * 4);
        reader.read_u8()?;
        character.game_version = reader.read_u8()?;
        reader.read_u16()?;
        reader.skip_bytes(4 * 12);
        reader.read_fixed_string(96)?
    } else {
        reader.skip_bytes(16);
        reader.read_u8()?;
        character.game_version = reader.read_u8()?;
        reader.read_u16()?;
        reader.skip_bytes(8 + 4 * 12);
        reader.read_fixed_string(60)?
    };
    reader.read_u64()?;
    character.name = if version > 97 {
        preview_name
    } else {
        legacy_name
    };
    character.hardcore = flags & FLAG_HARDCORE != 0;
    character.dead = flags & FLAG_DIED != 0;
    character.ladder = flags & FLAG_LADDER != 0;
    if version >= 104 {
        character.expansion = character.game_version > 1;
    } else {
        character.expansion = flags & FLAG_EXPANSION != 0;
        if !(1..=3).contains(&character.game_version) {
            character.game_version = if character.expansion { 2 } else { 1 };
        }
    }
    Ok(usize::from(skill_count))
}

/// Skills section (`if`): one byte per skill of the class, the points invested in it; the
/// header gives the number of bytes (30 in the files of the game), those beyond the skills of
/// a class are skipped.
fn read_skills(
    reader: &mut BitReader<'_>,
    character: &mut Character,
    skill_count: usize,
) -> Result<(), ReadError> {
    expect_marker(reader, 16, SKILLS_MARKER, Section::Skills)?;
    for points in character.skills.iter_mut().take(skill_count) {
        *points = reader.read_u8()?;
    }
    reader.skip_bytes(skill_count.saturating_sub(CLASS_SKILL_COUNT));
    Ok(())
}

/// Quests section (`Woo!`): keeps the quest words of each difficulty, and whether Anya's
/// scroll of resistance was read.
fn read_quests(reader: &mut BitReader<'_>, character: &mut Character) -> Result<(), ReadError> {
    expect_marker(reader, 32, QUESTS_MARKER, Section::Quests)?;
    reader.skip_bytes(QUESTS_HEADER_SIZE);
    for (words, scroll_read) in character.quests.iter_mut().zip(&mut character.anya_scrolls) {
        let start = reader.byte_position();
        for (word, offset) in words.iter_mut().zip(QUEST_OFFSETS) {
            reader.set_byte_position(start + offset);
            *word = reader.read_u16()?;
        }
        reader.set_byte_position(start + QUESTS_PER_DIFFICULTY);
        *scroll_read = words[PRISON_OF_ICE] & SCROLL_OF_RESISTANCE_READ != 0;
    }
    Ok(())
}

/// Waypoints section (`WS`): keeps the active waypoints of each difficulty.
fn read_waypoints(reader: &mut BitReader<'_>, character: &mut Character) -> Result<(), ReadError> {
    expect_marker(reader, 16, WAYPOINTS_MARKER, Section::Waypoints)?;
    reader.skip_bytes(WAYPOINTS_HEADER_SIZE);
    for waypoints in &mut character.waypoints {
        let start = reader.byte_position();
        reader.skip_bytes(WAYPOINT_FIELD_OFFSET);
        for active in waypoints {
            *active = reader.read_bool()?;
        }
        reader.set_byte_position(start + WAYPOINTS_PER_DIFFICULTY);
    }
    Ok(())
}

/// Skips the NPCs section, after checking its marker.
fn skip_npcs(reader: &mut BitReader<'_>) -> Result<(), ReadError> {
    expect_marker(reader, 16, NPCS_MARKER, Section::Npcs)?;
    reader.skip_bytes(52 - 2);
    Ok(())
}

/// Stats (`gf`): 9-bit identifier up to 0x1FF, then the value on the stat's `CSvBits`;
/// keeps the base attributes, the unused points, the maximum life, mana and stamina (whole
/// part), the experience and the gold.
fn read_stats(
    reader: &mut BitReader<'_>,
    character: &mut Character,
    tables: &CodecTables,
) -> Result<(), ReadError> {
    expect_marker(reader, 16, STATS_MARKER, Section::Stats)?;
    loop {
        let id = reader.read_bits(9)?;
        if id == 0x1FF {
            break;
        }
        let value = reader.read_bits(stat_of(tables, id)?.character_bits)?;
        match id {
            STAT_STRENGTH => character.strength = value,
            STAT_ENERGY => character.energy = value,
            STAT_DEXTERITY => character.dexterity = value,
            STAT_VITALITY => character.vitality = value,
            STAT_UNUSED_STAT_POINTS => character.unused_stat_points = value,
            STAT_UNUSED_SKILL_POINTS => character.unused_skill_points = value,
            STAT_MAX_LIFE => character.max_life = value,
            STAT_MAX_MANA => character.max_mana = value,
            STAT_MAX_STAMINA => character.max_stamina = value,
            STAT_EXPERIENCE => character.experience = value,
            STAT_GOLD => character.gold = value,
            STAT_STASH_GOLD => character.stash_gold = value,
            _ => {}
        }
    }
    reader.align_to_byte();
    Ok(())
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::{
        CLASS_SKILL_COUNT, Character, QUEST_COUNT, SkillButtons, WAYPOINT_COUNT, read_d2s,
        read_d2s_without_items,
    };
    use crate::bit_writer::BitWriter;
    use crate::error::{ReadError, Section};
    use crate::item::Item;
    use crate::item::tests::{
        LIST_HEADER_SIZE, RUNE_SIZE, expected_rune, list, rune, rune_list_span,
    };
    use crate::item_position::{Placement, place_item};
    use crate::weapon_set::WeaponSet;

    const HARDCORE: u32 = 0x04;
    const DIED: u32 = 0x08;
    const EXPANSION: u32 = 0x20;
    const LADDER: u32 = 0x40;

    /// Bytes of a corpse before its item list.
    const CORPSE_SIZE: usize = 12;

    /// Corpse section: `JM`, count, then for each corpse 12 bytes and its item list.
    fn corpses(lists: &[Vec<u8>]) -> Vec<u8> {
        lists.iter().fold(
            BitWriter::default()
                .write(0x4D4A, 16)
                .write(lists.len() as u64, 16)
                .bytes,
            |bytes, list| [bytes, vec![0xEE; CORPSE_SIZE], list.clone()].concat(),
        )
    }

    /// Minimal `.d2s` file, field by field; by default: version 105, Reign of the Warlock,
    /// one rune, nothing else.
    struct D2s {
        magic: u32,
        version: u32,
        flags: u32,
        class_id: u64,
        /// Bytes of the skills section; their number is the skill count of the header.
        skills: Vec<u8>,
        level: u64,
        last_save_time: u64,
        /// Tab of the weapon set in hand: 0 for the tab I, 1 for the tab II.
        active_weapon: u64,
        /// Words of the skill buttons: left and right of the set in hand, then of the other one.
        skill_buttons: [u64; 4],
        merc_flags: u64,
        merc_seed: u64,
        merc_name: u64,
        merc_type: u64,
        merc_xp: u64,
        game_version: u64,
        legacy_name: &'static str,
        preview_name: &'static str,
        quests_marker: u64,
        /// Words of the quests section: offset in the quest data (after the marker, the
        /// version and the size), value.
        quest_words: Vec<(usize, u16)>,
        waypoints_marker: u64,
        /// Bytes of the waypoints section: offset in the waypoint data (after the marker),
        /// value.
        waypoint_bytes: Vec<(usize, u8)>,
        npc_marker: u64,
        stats_marker: u64,
        skills_marker: u64,
        /// Stats: identifier, number of bits (`CSvBits`), value.
        stats: Vec<(u64, u32, u64)>,
        items: Vec<u8>,
        tail: Vec<u8>,
    }

    impl Default for D2s {
        fn default() -> D2s {
            D2s {
                magic: 0xAA55_AA55,
                version: 105,
                flags: EXPANSION,
                class_id: 3,
                skills: vec![0; 2],
                level: 12,
                last_save_time: 1_700_000_000,
                active_weapon: 0,
                skill_buttons: [0; 4],
                merc_flags: 0,
                merc_seed: 0,
                merc_name: 0,
                merc_type: 0,
                merc_xp: 0,
                game_version: 3,
                legacy_name: "Legacy",
                preview_name: "Synthe",
                quests_marker: 0x216F_6F57,
                quest_words: Vec::new(),
                waypoints_marker: 0x5357,
                waypoint_bytes: Vec::new(),
                npc_marker: 0x7701,
                stats_marker: 0x6667,
                skills_marker: 0x6669,
                stats: vec![(12, 7, 12)],
                items: list(&[rune(105, 0)]),
                tail: [corpses(&[]), b"jfkf\0".to_vec()].concat(),
            }
        }
    }

    impl D2s {
        fn bytes(&self) -> Vec<u8> {
            let mut writer = BitWriter::default()
                .write(u64::from(self.magic), 32)
                .write(u64::from(self.version), 32)
                .write(0, 32)
                .write(0, 32)
                .write(self.active_weapon, 32);
            if self.version < 104 {
                writer = writer.write_fixed_string(self.legacy_name, 16);
            }
            writer = writer
                .write(u64::from(self.flags), 32)
                .write(self.class_id, 8)
                .write(0, 8)
                .write(self.skills.len() as u64, 8)
                .write(self.level, 8)
                .write(0, 32)
                .write(self.last_save_time, 32)
                .write(0, 32)
                // hotkeys, none assigned
                .write_bytes(&[0xFF; 16 * 4]);
            for skill in self.skill_buttons {
                writer = writer.write(skill, 32);
            }
            writer = writer
                // appearance, town per difficulty, map seed
                .write_bytes(&[0xFF; 32 + 3 + 4])
                .write(self.merc_flags, 32)
                .write(self.merc_seed, 32)
                .write(self.merc_name, 16)
                .write(self.merc_type, 16)
                .write(self.merc_xp, 32);
            writer = if self.version >= 104 {
                writer
                    .write_bytes(&[0; 6 * 8 + 6 * 4 + 1])
                    .write(self.game_version, 8)
                    .write_bytes(&[0; 2 + 4 * 12])
                    .write_fixed_string(self.preview_name, 96)
            } else {
                writer
                    .write_bytes(&[0; 16 + 1])
                    .write(self.game_version, 8)
                    .write_bytes(&[0; 2 + 8 + 4 * 12])
                    .write_fixed_string(self.preview_name, 60)
            };
            let stats = self
                .stats
                .iter()
                .fold(BitWriter::default(), |writer, &(id, bits, value)| {
                    writer.write(id, 9).write(value, bits)
                })
                .write(0x1FF, 9)
                .bytes;
            writer
                .write(0, 64)
                .write(self.quests_marker, 32)
                .write_bytes(&self.quest_data())
                .write(self.waypoints_marker, 16)
                .write_bytes(&self.waypoint_data())
                .write(self.npc_marker, 16)
                .write_bytes(&[0; 52 - 2])
                .write(self.stats_marker, 16)
                .write_bytes(&stats)
                .write(self.skills_marker, 16)
                .write_bytes(&self.skills)
                .write_bytes(&self.items)
                .write_bytes(&self.tail)
                .bytes
        }

        /// Quests section after its marker: version 6, size 298, then the quest data.
        fn quest_data(&self) -> Vec<u8> {
            let mut data = [
                &6_u32.to_le_bytes()[..],
                &298_u16.to_le_bytes(),
                &[0; 3 * 96],
            ]
            .concat();
            for &(offset, word) in &self.quest_words {
                data[6 + offset..8 + offset].copy_from_slice(&word.to_le_bytes());
            }
            data
        }

        /// Waypoints section after its marker.
        fn waypoint_data(&self) -> Vec<u8> {
            let mut data = vec![0; 80 - 2];
            for &(offset, byte) in &self.waypoint_bytes {
                data[offset] = byte;
            }
            data
        }

        /// Position of the tail in the file.
        fn tail_start(&self) -> usize {
            self.bytes().len() - self.tail.len()
        }

        /// Position of the first item of the character's list.
        fn first_item_start(&self) -> usize {
            self.tail_start() - self.items.len() + LIST_HEADER_SIZE
        }
    }

    /// Character of the default file.
    fn expected() -> Character {
        expected_for(&D2s::default())
    }

    /// Character of the default file, its rune at the place it has in this file.
    fn expected_for(d2s: &D2s) -> Character {
        Character {
            version: 105,
            name: "Synthe".to_owned(),
            class_id: 3,
            level: 12,
            hardcore: false,
            dead: false,
            expansion: true,
            ladder: false,
            game_version: 3,
            last_save_time: 1_700_000_000,
            weapon_set_in_hand: WeaponSet::First,
            skill_buttons: [SkillButtons { left: 0, right: 0 }; 2],
            strength: 0,
            dexterity: 0,
            energy: 0,
            vitality: 0,
            unused_stat_points: 0,
            unused_skill_points: 0,
            skills: [0; CLASS_SKILL_COUNT],
            max_life: 0,
            max_mana: 0,
            max_stamina: 0,
            experience: 0,
            gold: 0,
            stash_gold: 0,
            has_mercenary: false,
            mercenary_type: None,
            mercenary_experience: None,
            mercenary_name: None,
            mercenary_dead: None,
            anya_scrolls: [false; 3],
            quests: [[0; QUEST_COUNT]; 3],
            waypoints: [[false; WAYPOINT_COUNT]; 3],
            items: vec![expected_rune(0, d2s.first_item_start())],
            item_list: Some(rune_list_span(d2s.first_item_start() - 2, 1)),
            corpse_items: Vec::new(),
            merc_items: Vec::new(),
            merc_item_list: None,
            golem_items: Vec::new(),
            item_error: None,
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_character_of_a_version_105_file() {
        assert_eq!(read_d2s(&D2s::default().bytes()), Ok(expected()));
    }

    #[tag(unit)]
    #[test]
    fn reads_the_skill_buttons_of_each_weapon_set_in_both_header_layouts() {
        // the header of the versions before 104 holds a name of 16 bytes before the buttons;
        // the last word uses its high bits: the whole word is kept
        for version in [97, 103, 104, 105] {
            let d2s = D2s {
                version,
                skill_buttons: [152, 155, 398, 0x8001_0002],
                ..D2s::default()
            };
            assert_eq!(
                read_d2s(&d2s.bytes()).unwrap().skill_buttons,
                [
                    SkillButtons {
                        left: 152,
                        right: 155
                    },
                    SkillButtons {
                        left: 398,
                        right: 0x8001_0002
                    },
                ],
                "version {version}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_header_tells_the_weapon_set_in_hand_and_the_buttons_follow_the_tabs() {
        // the first pair of the file is the one of the set in hand; a value unknown to the game
        // is read as the tab I
        let [in_hand, other] =
            [(152, 155), (398, 36)].map(|(left, right)| SkillButtons { left, right });
        for version in [97, 103, 104, 105] {
            for (active_weapon, weapon_set, buttons) in [
                (0, WeaponSet::First, [in_hand, other]),
                (1, WeaponSet::Second, [other, in_hand]),
                (2, WeaponSet::First, [in_hand, other]),
                (0x0100_0001, WeaponSet::First, [in_hand, other]),
                (u64::from(u32::MAX), WeaponSet::First, [in_hand, other]),
            ] {
                let bytes = D2s {
                    version,
                    active_weapon,
                    skill_buttons: [152, 155, 398, 36],
                    ..D2s::default()
                }
                .bytes();
                for read in [read_d2s, read_d2s_without_items] {
                    let character = read(&bytes).unwrap();
                    assert_eq!(
                        (character.weapon_set_in_hand, character.skill_buttons),
                        (weapon_set, buttons),
                        "version {version}, field {active_weapon}"
                    );
                }
            }
        }
    }

    /// A rune worn on the slot `slot` of the file.
    fn worn(slot: u8) -> Vec<u8> {
        place_item(&rune(105, 0), 105, Placement::Equipped { slot }).unwrap()
    }

    /// The body locations of `items`.
    fn body_locations(items: &[Item]) -> Vec<u8> {
        items.iter().map(|item| item.body_location).collect()
    }

    #[tag(unit)]
    #[test]
    fn the_hands_of_the_character_alone_are_numbered_by_tab() {
        // an item in a grid keeps the slot written in the file, whatever it is
        let mut in_a_grid = worn(4);
        in_a_grid[4] &= !0b0011_1000;
        let in_file = [worn(1), worn(4), worn(5), worn(11), worn(12), in_a_grid];
        let hands = list(&[worn(4), worn(5), worn(11)]);
        let mercenary = [b"jf".to_vec(), hands.clone(), b"kf\0".to_vec()].concat();
        let whole = [corpses(std::slice::from_ref(&hands)), mercenary].concat();
        // the reading that stops after the items of the character numbers them too
        for (tail, others) in [(whole, vec![4, 5, 11]), (vec![0; 4], vec![])] {
            for (active_weapon, expected) in [(0, [1, 4, 5, 11, 12, 4]), (1, [1, 11, 12, 4, 5, 4])]
            {
                let d2s = D2s {
                    active_weapon,
                    merc_seed: 1,
                    items: list(&in_file),
                    tail: tail.clone(),
                    ..D2s::default()
                };
                let character = read_d2s(&d2s.bytes()).unwrap();
                assert_eq!(character.item_error.is_some(), others.is_empty());
                assert_eq!(body_locations(&character.items), expected);
                assert_eq!(body_locations(&character.merc_items), others);
                assert_eq!(body_locations(&character.corpse_items), others);
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn reads_the_points_invested_in_each_skill_of_the_class() {
        let d2s = D2s {
            skills: (1..=30).collect(),
            ..D2s::default()
        };
        let expected_skills: Vec<u8> = (1..=30).collect();
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                skills: expected_skills.try_into().unwrap(),
                ..expected_for(&d2s)
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_skills_of_the_class_and_skips_the_bytes_beyond_them() {
        // the header gives the number of bytes of the section; the class has 30 skills
        let d2s = D2s {
            skills: (1..=32).collect(),
            ..D2s::default()
        };
        let expected_skills: Vec<u8> = (1..=30).collect();
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                skills: expected_skills.try_into().unwrap(),
                ..expected_for(&d2s)
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_gold_from_the_stats() {
        // strength (10 bits), gold and stash gold (25 bits each), level (7 bits): 76 bits,
        // realigned on the byte
        let d2s = D2s {
            stats: vec![
                (0, 10, 55),
                (14, 25, 990_000),
                (15, 25, 2_500_000),
                (12, 7, 80),
            ],
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                strength: 55,
                gold: 990_000,
                stash_gold: 2_500_000,
                ..expected_for(&d2s)
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_base_strength_and_dexterity_from_the_stats() {
        // dexterity before strength: each stat carries its identifier, the order is free
        let d2s = D2s {
            stats: vec![(2, 10, 77), (0, 10, 156), (12, 7, 80)],
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                strength: 156,
                dexterity: 77,
                ..expected_for(&d2s)
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_other_base_statistics_and_keeps_the_fractions_of_the_maxima() {
        // each stat on its `CSvBits`; life, mana and stamina hold 8 bits of fraction; the
        // current life, mana and stamina (6, 8, 10) are not kept
        let d2s = D2s {
            stats: vec![
                (1, 10, 35),
                (3, 10, 210),
                (4, 10, 5),
                (5, 8, 3),
                (6, 21, 100 << 8),
                (7, 21, (1_234 << 8) | 0xC0),
                (8, 21, 50 << 8),
                (9, 21, (456 << 8) | 0x01),
                (10, 21, 70 << 8),
                (11, 21, 789 << 8),
                (12, 7, 80),
                (13, 32, 1_500_000_000),
            ],
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                energy: 35,
                vitality: 210,
                unused_stat_points: 5,
                unused_skill_points: 3,
                max_life: (1_234 << 8) | 0xC0,
                max_mana: (456 << 8) | 0x01,
                max_stamina: 789 << 8,
                experience: 1_500_000_000,
                ..expected_for(&d2s)
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn an_absent_strength_or_dexterity_is_zero() {
        // the game does not write a stat whose value is zero
        let d2s = D2s {
            stats: vec![(14, 25, 990_000), (12, 7, 80)],
            ..D2s::default()
        };
        let character = read_d2s(&d2s.bytes()).unwrap();
        assert_eq!((character.strength, character.dexterity), (0, 0));
    }

    /// Offset of the "Prison of Ice" quest word in the quest data of a difficulty.
    fn prison_of_ice(difficulty: usize) -> usize {
        96 * difficulty + 74
    }

    #[tag(unit)]
    #[test]
    fn reads_whether_anya_s_scroll_was_read_in_each_difficulty() {
        // bit 7 of the "Prison of Ice" word; the other bits of the quest (completed,
        // started...) do not count
        for (words, anya_scrolls) in [
            ([0x0080, 0x0000, 0x0000], [true, false, false]),
            ([0x0000, 0x0080, 0x0000], [false, true, false]),
            ([0x0000, 0x0000, 0x0080], [false, false, true]),
            ([0x178D, 0xFF7F, 0x1789], [true, false, true]),
        ] {
            let d2s = D2s {
                quest_words: (0..3).map(|d| (prison_of_ice(d), words[d])).collect(),
                ..D2s::default()
            };
            assert_eq!(
                read_d2s(&d2s.bytes()).unwrap().anya_scrolls,
                anya_scrolls,
                "words {words:x?}"
            );
        }
    }

    /// Byte offsets of the quest words in the quest data of a difficulty, in the order of
    /// the game (dschu012/d2s, `src/d2/versions/default_header.ts`).
    const QUEST_OFFSETS: [usize; QUEST_COUNT] = [
        2, 4, 6, 8, 10, 12, 18, 20, 22, 24, 26, 28, 34, 36, 38, 40, 42, 44, 50, 52, 54, 70, 72, 74,
        76, 78, 80,
    ];

    /// A distinct word for each quest of each difficulty, its two bytes different.
    fn distinct_word(difficulty: usize, quest: usize) -> u16 {
        u16::try_from(difficulty * QUEST_COUNT + quest + 1).unwrap() * 0x0101
    }

    #[tag(unit)]
    #[test]
    fn reads_the_27_quest_words_of_each_difficulty() {
        let quest_words = (0..3)
            .flat_map(|d| {
                QUEST_OFFSETS
                    .iter()
                    .enumerate()
                    .map(move |(q, offset)| (96 * d + offset, distinct_word(d, q)))
            })
            .collect();
        let d2s = D2s {
            quest_words,
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()).unwrap().quests,
            std::array::from_fn(|d| std::array::from_fn(|q| distinct_word(d, q)))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_words_between_the_quests_do_not_count() {
        // every word of the quest data set, but those of the quests
        let quest_words = (0..3 * 96)
            .step_by(2)
            .filter(|offset| !QUEST_OFFSETS.contains(&(offset % 96)))
            .map(|offset| (offset, 0xFFFF))
            .collect();
        let d2s = D2s {
            quest_words,
            ..D2s::default()
        };
        assert_eq!(read_d2s(&d2s.bytes()), Ok(expected()));
    }

    /// Bytes of the waypoint field of a difficulty (39 bits, least significant first, after
    /// 6 bytes and then 2 bytes of the difficulty).
    fn waypoint_field(difficulty: usize, field: u64) -> Vec<(usize, u8)> {
        (0..5)
            .map(|byte| (6 + 24 * difficulty + 2 + byte, field.to_le_bytes()[byte]))
            .collect()
    }

    /// Waypoints of a field: bit `i` for waypoint `i`.
    fn waypoints_of(field: u64) -> [bool; WAYPOINT_COUNT] {
        std::array::from_fn(|i| field >> i & 1 != 0)
    }

    #[tag(unit)]
    #[test]
    fn reads_the_39_waypoints_of_each_difficulty() {
        let fields = [0x00_0000_0001, 0x40_0000_0000, 0x2A_D5AA_55A5];
        let d2s = D2s {
            waypoint_bytes: (0..3).flat_map(|d| waypoint_field(d, fields[d])).collect(),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()).unwrap().waypoints,
            fields.map(waypoints_of)
        );
    }

    #[tag(unit)]
    #[test]
    fn the_bytes_around_the_waypoint_fields_do_not_count() {
        // every bit of the waypoint data set, but those of the three 39-bit fields
        let waypoint_bytes = (0..80 - 2)
            .map(|offset| (offset, 0xFF))
            .chain((0..3).flat_map(|d| waypoint_field(d, 0x80_0000_0000)))
            .collect();
        let d2s = D2s {
            waypoint_bytes,
            ..D2s::default()
        };
        assert_eq!(read_d2s(&d2s.bytes()), Ok(expected()));
    }

    #[tag(unit)]
    #[test]
    fn reads_each_character_flag() {
        for (flags, hardcore, dead, ladder) in [
            (0, false, false, false),
            (HARDCORE, true, false, false),
            (DIED, false, true, false),
            (LADDER, false, false, true),
            (HARDCORE | DIED | LADDER, true, true, true),
        ] {
            let d2s = D2s {
                flags: flags | EXPANSION,
                ..D2s::default()
            };
            assert_eq!(
                read_d2s(&d2s.bytes()),
                Ok(Character {
                    hardcore,
                    dead,
                    ladder,
                    ..expected()
                }),
                "flags {flags:#x}"
            );
        }
    }

    /// Reads the file of this version, flags and stored game version; checks the game
    /// version and expansion read, and that the items were read.
    fn assert_game(version: u32, flags: u32, stored: u64, game_version: u8, expansion: bool) {
        let d2s = D2s {
            version,
            flags,
            game_version: stored,
            // the name of version 97
            legacy_name: "Synthe",
            items: list(&[rune(version, 0)]),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                version,
                game_version,
                expansion,
                ..expected_for(&d2s)
            }),
            "version {version}, flags {flags:#x}, game {stored}"
        );
    }

    #[tag(unit)]
    #[test]
    fn recent_formats_take_the_expansion_from_the_game_version() {
        assert_game(105, 0, 1, 1, false);
        assert_game(105, EXPANSION, 1, 1, false);
        assert_game(105, 0, 2, 2, true);
        assert_game(104, 0, 3, 3, true);
    }

    #[tag(unit)]
    #[test]
    fn takes_the_name_from_the_preview_after_version_97() {
        for (version, name) in [(98, "Preview"), (103, "Preview"), (97, "Legacy")] {
            let d2s = D2s {
                version,
                legacy_name: "Legacy",
                preview_name: "Preview",
                items: list(&[rune(version, 0)]),
                ..D2s::default()
            };
            assert_eq!(
                read_d2s(&d2s.bytes()),
                Ok(Character {
                    version,
                    name: name.to_owned(),
                    ..expected_for(&d2s)
                }),
                "version {version}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn older_formats_take_the_expansion_from_the_flags() {
        assert_game(103, 0, 1, 1, false);
        assert_game(103, EXPANSION, 1, 1, true);
        assert_game(103, EXPANSION, 3, 3, true);
        assert_game(97, 0, 2, 2, false);
        // game version missing or unknown: 2 with the expansion, 1 without
        assert_game(103, EXPANSION, 0, 2, true);
        assert_game(103, 0, 0, 1, false);
        assert_game(99, EXPANSION, 4, 2, true);
        assert_game(99, 0, 4, 1, false);
    }

    /// Position of the first item of the first corpse.
    fn first_corpse_item(d2s: &D2s) -> usize {
        d2s.tail_start() + LIST_HEADER_SIZE + CORPSE_SIZE + LIST_HEADER_SIZE
    }

    #[tag(unit)]
    #[test]
    fn reads_the_items_of_each_corpse() {
        let corpses = corpses(&[list(&[rune(105, 1)]), list(&[rune(105, 2), rune(105, 3)])]);
        let d2s = D2s {
            tail: [corpses, b"jfkf\0".to_vec()].concat(),
            ..D2s::default()
        };
        let first = first_corpse_item(&d2s);
        let second = first + RUNE_SIZE + CORPSE_SIZE + LIST_HEADER_SIZE;
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                corpse_items: vec![
                    expected_rune(1, first),
                    expected_rune(2, second),
                    expected_rune(3, second + RUNE_SIZE)
                ],
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn any_mercenary_field_means_a_mercenary() {
        // after the empty corpse section and the mercenary marker
        let merc_start = D2s::default().tail_start() + LIST_HEADER_SIZE + 2 + LIST_HEADER_SIZE;
        for (merc_seed, merc_name, merc_xp, has_mercenary) in [
            (0, 0, 0, false),
            (7, 0, 0, true),
            (0, 3, 0, true),
            (0, 0, 1000, true),
        ] {
            let (mercenary, merc_items, merc_item_list) = if has_mercenary {
                (
                    list(&[rune(105, 4)]),
                    vec![expected_rune(4, merc_start)],
                    Some(rune_list_span(merc_start - 2, 1)),
                )
            } else {
                (Vec::new(), Vec::new(), None)
            };
            let d2s = D2s {
                merc_seed,
                merc_name,
                merc_xp,
                tail: [corpses(&[]), b"jf".to_vec(), mercenary, b"kf\0".to_vec()].concat(),
                ..D2s::default()
            };
            assert_eq!(
                read_d2s(&d2s.bytes()),
                Ok(Character {
                    has_mercenary,
                    mercenary_type: has_mercenary.then_some(0),
                    mercenary_experience: has_mercenary.then(|| u32::try_from(merc_xp).unwrap()),
                    mercenary_name: has_mercenary.then(|| u16::try_from(merc_name).unwrap()),
                    mercenary_dead: has_mercenary.then_some(false),
                    merc_items,
                    merc_item_list,
                    ..expected()
                }),
                "mercenary {merc_seed} {merc_name} {merc_xp}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_experience_of_the_mercenary_only_when_there_is_one() {
        // without a mercenary, the stored type is ignored and no experience is kept
        for (merc_seed, merc_type, merc_xp, mercenary_experience) in [
            (0, 0, 0, None),
            (0, 34, 0, None),
            (7, 34, 0, Some(0)),
            (0, 0, 1000, Some(1000)),
            (7, 34, 110_609_912, Some(110_609_912)),
            (7, 0, 0xFFFF_FFFF, Some(u32::MAX)),
        ] {
            let d2s = D2s {
                merc_seed,
                merc_type,
                merc_xp,
                tail: [corpses(&[]), b"jf".to_vec(), list(&[]), b"kf\0".to_vec()].concat(),
                ..D2s::default()
            };
            let character = read_d2s(&d2s.bytes()).unwrap();
            assert_eq!(
                character.mercenary_experience, mercenary_experience,
                "mercenary {merc_seed}, type {merc_type}, experience {merc_xp}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_name_number_of_the_mercenary_only_when_there_is_one() {
        // name number 0 is the first name of the list; without a mercenary, it is ignored
        for (merc_seed, merc_name, mercenary_name) in [
            (0, 0, None),
            (7, 0, Some(0)),
            (0, 18, Some(18)),
            (7, 0xFFFF, Some(0xFFFF)),
        ] {
            let d2s = D2s {
                merc_seed,
                merc_name,
                tail: [corpses(&[]), b"jf".to_vec(), list(&[]), b"kf\0".to_vec()].concat(),
                ..D2s::default()
            };
            let character = read_d2s(&d2s.bytes()).unwrap();
            assert_eq!(
                character.mercenary_name, mercenary_name,
                "mercenary {merc_seed}, name {merc_name}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_mercenary_is_dead_when_bit_16_of_its_flags_is_set() {
        // without a mercenary, the flags are ignored
        for (merc_seed, merc_flags, mercenary_dead) in [
            (0, 0x0001_0000, None),
            (7, 0, Some(false)),
            (7, 0x0001_0000, Some(true)),
            (7, 0xFFFF_FFFF, Some(true)),
            (7, 0xFFFE_FFFF, Some(false)),
        ] {
            let d2s = D2s {
                merc_flags,
                merc_seed,
                tail: [corpses(&[]), b"jf".to_vec(), list(&[]), b"kf\0".to_vec()].concat(),
                ..D2s::default()
            };
            let character = read_d2s(&d2s.bytes()).unwrap();
            assert_eq!(
                character.mercenary_dead, mercenary_dead,
                "mercenary {merc_seed}, flags {merc_flags:#x}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_type_of_the_mercenary_only_when_there_is_one() {
        // type 0 is a real mercenary type; without a mercenary, the stored type is ignored
        for (merc_seed, merc_type, mercenary_type) in [
            (0, 0, None),
            (0, 34, None),
            (7, 0, Some(0)),
            (7, 34, Some(34)),
            (7, 0xFFFF, Some(0xFFFF)),
        ] {
            let d2s = D2s {
                merc_seed,
                merc_type,
                tail: [corpses(&[]), b"jf".to_vec(), list(&[]), b"kf\0".to_vec()].concat(),
                ..D2s::default()
            };
            let character = read_d2s(&d2s.bytes()).unwrap();
            assert_eq!(
                character.mercenary_type, mercenary_type,
                "mercenary {merc_seed}, type {merc_type}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn records_where_an_empty_item_list_lies() {
        let d2s = D2s {
            items: list(&[]),
            ..D2s::default()
        };
        // the count follows the `JM` marker, just before the tail
        let count_offset = d2s.tail_start() - 2;
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                items: Vec::new(),
                item_list: Some(rune_list_span(count_offset, 0)),
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn records_where_an_empty_mercenary_list_lies() {
        let d2s = D2s {
            merc_seed: 1,
            tail: [corpses(&[]), b"jf".to_vec(), list(&[]), b"kf\0".to_vec()].concat(),
            ..D2s::default()
        };
        // after the empty corpse section, the mercenary marker and the `JM` marker
        let count_offset = d2s.tail_start() + LIST_HEADER_SIZE + 2 + 2;
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                has_mercenary: true,
                mercenary_type: Some(0),
                mercenary_experience: Some(0),
                mercenary_name: Some(0),
                mercenary_dead: Some(false),
                merc_item_list: Some(rune_list_span(count_offset, 0)),
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn reads_the_golem_item_after_its_marker_and_flag() {
        let d2s = D2s {
            tail: [corpses(&[]), b"jfkf\x01".to_vec(), rune(105, 6)].concat(),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                // after the empty corpse section, the golem marker and its flag
                golem_items: vec![expected_rune(6, d2s.tail_start() + LIST_HEADER_SIZE + 5)],
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn no_golem_without_its_marker_and_its_flag_is_then_not_read() {
        // flag 0 (default file), wrong marker with a flag, wrong marker at the end of file
        for golem in [&b"kf\0"[..], b"xx\x01", b"xx"] {
            let d2s = D2s {
                tail: [corpses(&[]), b"jf".to_vec(), golem.to_vec()].concat(),
                ..D2s::default()
            };
            assert_eq!(read_d2s(&d2s.bytes()), Ok(expected()), "golem {golem:?}");
        }
    }

    #[tag(unit)]
    #[test]
    fn an_unreadable_item_list_goes_into_the_item_error() {
        let d2s = D2s {
            items: b"JN\0\0".to_vec(),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                items: Vec::new(),
                item_list: None,
                item_error: Some(ReadError::ItemListExpected { found: 0x4E4A }),
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_items_read_before_a_missing_corpse_section() {
        let d2s = D2s {
            tail: b"xx\0\0".to_vec(),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                item_error: Some(ReadError::MissingSection {
                    section: Section::Corpses
                }),
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn keeps_the_items_read_before_a_missing_mercenary_section() {
        let d2s = D2s {
            tail: [corpses(&[list(&[rune(105, 1)])]), b"jg".to_vec()].concat(),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                corpse_items: vec![expected_rune(1, first_corpse_item(&d2s))],
                item_error: Some(ReadError::MissingSection {
                    section: Section::Mercenary
                }),
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_a_file_without_the_signature() {
        let d2s = D2s {
            magic: 0xAA55_AA54,
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Err(ReadError::InvalidSignature { found: 0xAA55_AA54 })
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_the_versions_before_97() {
        let d2s = D2s {
            version: 96,
            items: list(&[rune(97, 0)]),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Err(ReadError::UnsupportedVersion { version: 96 })
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_a_missing_section_before_the_items() {
        let cases = [
            (
                D2s {
                    quests_marker: 0x216F_6F58,
                    ..D2s::default()
                },
                Section::Quests,
            ),
            (
                D2s {
                    waypoints_marker: 0x5358,
                    ..D2s::default()
                },
                Section::Waypoints,
            ),
            (
                D2s {
                    npc_marker: 0x7702,
                    ..D2s::default()
                },
                Section::Npcs,
            ),
            (
                D2s {
                    stats_marker: 0x6668,
                    ..D2s::default()
                },
                Section::Stats,
            ),
            (
                D2s {
                    skills_marker: 0x666A,
                    ..D2s::default()
                },
                Section::Skills,
            ),
        ];
        for (d2s, section) in cases {
            assert_eq!(
                read_d2s(&d2s.bytes()),
                Err(ReadError::MissingSection { section }),
                "{section:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_reading_without_items_stops_before_them_and_refuses_what_the_full_reading_refuses() {
        let without_items = |character: Character| Character {
            items: Vec::new(),
            item_list: None,
            corpse_items: Vec::new(),
            merc_items: Vec::new(),
            merc_item_list: None,
            golem_items: Vec::new(),
            item_error: None,
            ..character
        };
        let readable = [
            D2s {
                tail: [corpses(&[list(&[rune(105, 1)])]), b"jg".to_vec()].concat(),
                ..D2s::default()
            },
            // the items cannot be read: not an error of the reading without them
            D2s {
                items: b"JN\0\0".to_vec(),
                ..D2s::default()
            },
        ];
        for d2s in readable {
            let bytes = d2s.bytes();
            assert_eq!(
                read_d2s_without_items(&bytes),
                read_d2s(&bytes).map(without_items)
            );
        }
        let refused = [
            D2s {
                magic: 0xAA55_AA54,
                ..D2s::default()
            },
            D2s {
                version: 96,
                ..D2s::default()
            },
            D2s {
                skills_marker: 0x666A,
                ..D2s::default()
            },
        ];
        for d2s in refused {
            let bytes = d2s.bytes();
            assert!(read_d2s_without_items(&bytes).is_err());
            assert_eq!(read_d2s_without_items(&bytes), read_d2s(&bytes));
        }
    }

    #[tag(unit)]
    #[test]
    fn classic_characters_have_no_mercenary_or_golem_section() {
        let d2s = D2s {
            game_version: 1,
            merc_seed: 1,
            tail: [corpses(&[]), b"??".to_vec()].concat(),
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Ok(Character {
                game_version: 1,
                expansion: false,
                has_mercenary: true,
                mercenary_type: Some(0),
                mercenary_experience: Some(0),
                mercenary_name: Some(0),
                mercenary_dead: Some(false),
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn refuses_an_unknown_stat() {
        // 511 is the terminator; 510 has no definition
        let d2s = D2s {
            stats: vec![(510, 1, 0)],
            ..D2s::default()
        };
        assert_eq!(
            read_d2s(&d2s.bytes()),
            Err(ReadError::UnknownStat { id: 510 })
        );
    }

    #[tag(unit)]
    #[test]
    fn a_file_cut_in_a_quest_word_or_a_waypoint_field_is_refused() {
        let bytes = D2s::default().bytes();
        let start = |marker: &[u8]| {
            bytes
                .windows(marker.len())
                .position(|window| window == marker)
                .unwrap()
        };
        // first quest word: marker, version and size, then 2 bytes
        let quest_word = start(b"Woo!") + 4 + 6 + 2;
        // first waypoint field: marker, 6 bytes, then 2 bytes
        let waypoint_field = start(b"WS") + 2 + 6 + 2;
        // a word is read whole, a waypoint field bit by bit
        assert_eq!(
            read_d2s(&bytes[..quest_word + 1]),
            Err(ReadError::EndOfFile {
                bit: quest_word as u64 * 8
            })
        );
        assert_eq!(
            read_d2s(&bytes[..waypoint_field + 1]),
            Err(ReadError::EndOfFile {
                bit: (waypoint_field as u64 + 1) * 8
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_end_of_file_is_fatal_only_before_the_items() {
        let bytes = D2s::default().bytes();
        let items_start = bytes.len() - D2s::default().tail.len() - D2s::default().items.len();
        // cut in the skills marker, before the 2 skill bytes
        assert_eq!(
            read_d2s(&bytes[..items_start - 3]),
            Err(ReadError::EndOfFile {
                bit: (items_start as u64 - 4) * 8
            })
        );
        // cut in the skill bytes, after the first one
        assert_eq!(
            read_d2s(&bytes[..items_start - 1]),
            Err(ReadError::EndOfFile {
                bit: (items_start as u64 - 1) * 8
            })
        );
        let tail_start = bytes.len() - D2s::default().tail.len();
        assert_eq!(
            read_d2s(&bytes[..tail_start]),
            Ok(Character {
                item_error: Some(ReadError::EndOfFile {
                    bit: tail_start as u64 * 8
                }),
                ..expected()
            })
        );
    }

    #[tag(unit)]
    #[test]
    fn the_list_of_an_unreadable_item_is_lost_and_the_reading_stops() {
        // the second item of the mercenary list is cut after 2 bytes
        let d2s = D2s {
            merc_seed: 1,
            tail: [
                corpses(&[list(&[rune(105, 1)])]),
                b"jfJM\x02\0".to_vec(),
                rune(105, 2),
                vec![0; 2],
            ]
            .concat(),
            ..D2s::default()
        };
        let bytes = d2s.bytes();
        assert_eq!(
            read_d2s(&bytes),
            Ok(Character {
                has_mercenary: true,
                mercenary_type: Some(0),
                mercenary_experience: Some(0),
                mercenary_name: Some(0),
                mercenary_dead: Some(false),
                corpse_items: vec![expected_rune(1, first_corpse_item(&d2s))],
                item_error: Some(ReadError::EndOfFile {
                    bit: (bytes.len() as u64 - 2) * 8
                }),
                ..expected()
            })
        );
    }
}
