//! Level and identity of the mercenaries of the reference saves (`backend/testdata/saves/`),
//! from the type, the name number and the experience read in the file
//! (`d2r_game_data::mercenaries` and `d2r_core::mercenary_identity`).

use std::path::Path;

use d2r_core::mercenary_identity::{self, MercenaryIdentity};
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_game_data::mercenaries::Mercenaries;
use d2r_game_data::skills_and_classes::SkillsAndClasses;
use d2r_game_data::string_table::StringTable;
use d2r_save::character::{Character, read_d2s};
use d2r_test_tag::tag;

/// Reads a character of `backend/testdata/saves/`.
fn read(name: &str) -> Character {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/saves")
        .join(name);
    read_d2s(&std::fs::read(&path).unwrap()).unwrap()
}

/// Level of the mercenary of the reference character `name`, `None` without one.
fn mercenary_level(name: &str) -> Option<u8> {
    let character = read(name);
    let mercenary_type = character.mercenary_type?;
    let experience = character.mercenary_experience?;
    Mercenaries::game(GameKind::Warlock).level(mercenary_type, experience)
}

#[tag(integration)]
#[test]
fn levels_of_the_mercenaries_of_the_reference_characters() {
    for (file, level) in [
        ("Eikar.d2s", Some(94)),
        ("Lydia.d2s", Some(94)),
        ("Mule-OneHand.d2s", None),
        ("TotoI.d2s", None),
    ] {
        assert_eq!(mercenary_level(file), level, "{file}");
    }
}

/// Identity of the mercenary of the reference character `name` in `language`.
fn identity(name: &str, language: Language) -> Option<MercenaryIdentity> {
    mercenary_identity::identity(
        Mercenaries::game(GameKind::Warlock),
        &read(name),
        StringTable::game(),
        SkillsAndClasses::game(GameKind::Warlock),
        language,
    )
}

/// Identity of a living desert mercenary of act 2.
fn desert(
    (name, variant): (&str, &str),
    difficulty: u8,
    (level, experience): (u8, u32),
    (level_experience, next_level_experience): (u64, u64),
) -> Option<MercenaryIdentity> {
    Some(MercenaryIdentity {
        name: name.to_owned(),
        kind: "Desert Mercenary".to_owned(),
        act: 2,
        difficulty,
        variant: variant.to_owned(),
        // in English, the name of a mercenary skill is its identifier
        variant_skill: variant.to_owned(),
        dead: false,
        level,
        experience,
        level_experience,
        next_level_experience: Some(next_level_experience),
    })
}

/// Eikar's (type 34, Holy Freeze in Hell, name number 1: `merca202`), Ilda's (12, Prayer in
/// Hell, 18: `merca219`) and Lydia's (11, Might in Nightmare, 9: `merca210`); `Exp/Lvl` 130,
/// 130 and 120 at their level, so level `L` is reached at `Exp/Lvl × L² × (L + 1)`.
#[tag(integration)]
#[test]
fn identities_of_the_mercenaries_of_the_reference_characters() {
    assert_eq!(
        identity("Eikar.d2s", Language::En),
        desert(
            ("Alhizeer", "Holy Freeze"),
            3,
            (94, 110_609_912),
            (109_124_600, 112_632_000)
        )
    );
    assert_eq!(
        identity("Ilda.d2s", Language::En),
        desert(
            ("Zanarhi", "Prayer"),
            3,
            (90, 96_746_406),
            (95_823_000, 99_040_760)
        )
    );
    assert_eq!(
        identity("Lydia.d2s", Language::En),
        desert(
            ("Fazel", "Might"),
            2,
            (94, 100_734_770),
            (100_730_400, 103_968_000)
        )
    );
    assert_eq!(identity("TotoI.d2s", Language::En), None);
}

#[tag(integration)]
#[test]
fn identity_of_a_mercenary_of_the_reference_characters_in_french() {
    let eikar = identity("Eikar.d2s", Language::Fr).unwrap();
    assert_eq!(
        (
            eikar.name.as_str(),
            eikar.kind.as_str(),
            eikar.variant.as_str(),
            eikar.variant_skill.as_str()
        ),
        (
            "Alhizir",
            "Mercenaire du désert",
            "Immobilisation sacrée",
            "Holy Freeze"
        )
    );
}
