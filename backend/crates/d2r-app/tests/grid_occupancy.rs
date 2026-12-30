//! The cells taken in the grids of the reference characters, as the move of an item sees them
//! (`d2r_core::placement::occupancy`), are those the application shows: the cells of the
//! listed items plus the hidden cells (miscellaneous items) of the scan.

use std::path::{Path, PathBuf};

use d2r_app::save_store::FileMetadata;
use d2r_app::scan::character_scan::scan_character;
use d2r_app::scan::item_keys::ItemKeys;
use d2r_app::scan::{Languages, MiscItems, ScanView};
use d2r_app::time::timestamp::Timestamp;
use d2r_core::placement::Rect;
use d2r_core::placement::occupancy::character_occupancy;
use d2r_core::scan_labels::Location;
use d2r_game_data::codec_tables::CodecTables;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::character::read_d2s;
use d2r_test_tag::tag;

/// Reference characters of `backend/testdata/saves/`.
const CHARACTERS: [&str; 11] = [
    "Baltazar.d2s",
    "Clood.d2s",
    "Eikar.d2s",
    "Lydia.d2s",
    "Mule-OneHand.d2s",
    "MuleItemIII.d2s",
    "MuleItemV.d2s",
    "MuleItemVI.d2s",
    "Picsou.d2s",
    "Qarom.d2s",
    "TotoI.d2s",
];

/// Folder `backend/testdata/saves/`.
fn saves() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves")
}

/// Rectangles as `(x, y, width, height)`, sorted.
fn sorted(rects: impl Iterator<Item = (u16, u16, u32, u32)>) -> Vec<(u16, u16, u32, u32)> {
    let mut rects: Vec<_> = rects.collect();
    rects.sort_unstable();
    rects
}

#[tag(integration)]
#[test]
fn the_cells_taken_in_the_grids_of_the_reference_characters_are_those_the_application_shows() {
    let languages = Languages {
        ui: Language::En,
        items: Language::En,
    };
    for name in CHARACTERS {
        let path = saves().join(name);
        let bytes = std::fs::read(&path).expect("reference save");
        let character = read_d2s(&bytes).expect("readable reference save");
        let detail = scan_character(
            Ok((&character, &bytes)),
            &path,
            FileMetadata {
                modified: Timestamp::from_millis(0),
                size: 0,
            },
            "",
            &[],
            ScanView {
                languages,
                misc_items: MiscItems::Hidden,
                keys: &ItemKeys::default(),
            },
        );
        for location in [Location::Inventory, Location::Stash, Location::Cube] {
            let shown = detail
                .items
                .iter()
                .filter(|record| record.location == location)
                .map(|record| {
                    (
                        record.x,
                        record.y,
                        record.item.inv_width,
                        record.item.inv_height,
                    )
                })
                .chain(
                    detail
                        .hidden_cells
                        .iter()
                        .filter(|cells| cells.location == location)
                        .map(|cells| (cells.x, cells.y, cells.width, cells.height)),
                );
            let occupied =
                character_occupancy(CodecTables::game(GameKind::Warlock), &character, location)
                    .expect("grid of a character")
                    .occupied
                    .into_iter()
                    .map(
                        |Rect {
                             x,
                             y,
                             width,
                             height,
                         }| (x, y, width, height),
                    );
            assert_eq!(sorted(occupied), sorted(shown), "{name} {location:?}");
        }
    }
}
