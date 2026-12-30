//! Modes of the reference saves (`backend/testdata/saves/`): a character by its game version
//! and its hardcore flag, a shared stash by its file name (`d2r_core::game_mode`); a Classic
//! character has no mode.

use std::path::{Path, PathBuf};

use d2r_core::game_mode::{GameMode, is_classic};
use d2r_game_data::game_kind::GameKind::{Expansion, Warlock};
use d2r_save::character::read_d2s;
use d2r_save::stash::read_d2i;
use d2r_test_tag::tag;

/// Path of a save of `backend/testdata/saves/`.
fn path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name)
}

#[tag(integration)]
#[test]
fn the_mode_of_a_reference_character_is_its_game_version_and_its_hardcore_flag() {
    for (file, game_version, mode) in [
        ("Eikar.d2s", 3, Some(GameMode::new(Warlock, false))),
        ("TestHardcore.d2s", 3, Some(GameMode::new(Warlock, true))),
        (
            "Testexpension.d2s",
            2,
            Some(GameMode::new(Expansion, false)),
        ),
        (
            "TestExpensionHC.d2s",
            2,
            Some(GameMode::new(Expansion, true)),
        ),
        ("TestClassic.d2s", 1, None),
        ("TestClassicHC.d2s", 1, None),
    ] {
        let character = read_d2s(&std::fs::read(path(file)).unwrap()).unwrap();
        assert_eq!(character.game_version, game_version, "{file}");
        assert_eq!(is_classic(character.game_version), mode.is_none(), "{file}");
        assert_eq!(
            GameMode::of_character(character.game_version, character.hardcore),
            mode,
            "{file}"
        );
    }
}

#[tag(integration)]
#[test]
fn the_mode_of_a_reference_shared_stash_is_read_from_its_file_name() {
    for (file, mode) in [
        (
            "ModernSharedStashSoftCoreV2.d2i",
            GameMode::new(Warlock, false),
        ),
        (
            "ModernSharedStashHardCoreV2.d2i",
            GameMode::new(Warlock, true),
        ),
        ("SharedStashHardCoreV2.d2i", GameMode::new(Expansion, true)),
    ] {
        let tabs = read_d2i(&std::fs::read(path(file)).unwrap());
        assert!(!tabs.is_empty(), "{file}");
        assert_eq!(GameMode::of_shared_stash(file), mode, "{file}");
    }
}
