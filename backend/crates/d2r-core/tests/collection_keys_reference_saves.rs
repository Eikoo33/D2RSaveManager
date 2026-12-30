//! The key of the collection catalogue (`d2r_core::collection_catalogue`) of each item of the
//! reference saves, socketed items included: the key of the item as saved is the key of its
//! description, in every catalogue and every language.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use d2r_core::collection_catalogue::Catalogue;
use d2r_core::describe::item_describer::ItemDescriber;
use d2r_game_data::game_kind::GameKind;
use d2r_game_data::language::Language;
use d2r_save::character::read_d2s;
use d2r_save::item::Item;
use d2r_save::stash::read_d2i;
use d2r_test_tag::tag;

/// The reference saves of `backend/testdata/saves/`.
fn reference_saves() -> Vec<PathBuf> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/saves");
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .expect("reference saves")
        .map(|entry| entry.expect("a reference save").path())
        .collect();
    files.sort();
    files
}

/// The items of the save `file`, at the top: of a character, its own, those of its
/// mercenary, of its corpse and of its golem; of a shared stash, those of every tab.
fn top_items(file: &Path) -> Vec<Item> {
    let bytes = std::fs::read(file).expect("a reference save");
    match file.extension().and_then(|extension| extension.to_str()) {
        Some("d2s") => {
            let character = read_d2s(&bytes).expect("a readable reference character");
            [
                character.items,
                character.merc_items,
                character.corpse_items,
                character.golem_items,
            ]
            .concat()
        }
        _ => read_d2i(&bytes)
            .into_iter()
            .flat_map(|tab| tab.items)
            .collect(),
    }
}

/// `item` then the items socketed in it, at every depth.
fn with_socketed(item: &Item) -> Vec<&Item> {
    let mut items = vec![item];
    for socketed in &item.socketed {
        items.extend(with_socketed(socketed));
    }
    items
}

#[tag(integration)]
#[test]
fn the_key_of_each_item_of_the_reference_saves_as_saved_is_the_key_of_its_description() {
    let describer = ItemDescriber::game(GameKind::Warlock);
    let mut kinds = BTreeSet::new();
    let mut items = 0;
    for file in reference_saves() {
        let saved = top_items(&file);
        for item in saved.iter().flat_map(with_socketed) {
            items += 1;
            for kind in GameKind::ALL {
                let catalogue = Catalogue::game(kind);
                let key =
                    catalogue.key_of_saved(item, describer.uniques_and_sets, describer.runewords);
                for language in Language::ALL {
                    let described = describer.describe_item(item, 99, language);
                    assert_eq!(
                        key,
                        catalogue.key_of(&described, language),
                        "{} {kind:?} {language:?} {} {:?}",
                        file.display(),
                        item.code,
                        item.quality
                    );
                }
                kinds.extend(
                    key.and_then(|key| key.split_once(':'))
                        .map(|(kind, _)| kind),
                );
            }
        }
    }
    // every kind of entry is among them
    assert!(items > 600, "{items} items");
    assert_eq!(kinds, ["rune", "runeword", "set", "unique"].into());
}
