//! Level of the mercenaries of the reference saves (`backend/testdata/saves/`), from the
//! type and the experience read in the file (`d2r_core::mercenaries`).

use std::path::Path;

use d2r_core::mercenaries::Mercenaries;
use d2r_save::character::{Character, read_d2s};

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
    Mercenaries::game().level(mercenary_type, experience)
}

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
