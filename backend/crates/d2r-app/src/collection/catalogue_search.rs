//! The search of the catalogue by name: the entries of the kind of game shown that match, each
//! with the number of copies the last scan lists and its state in the global collection.

use std::collections::HashMap;

use d2r_core::codec_tables::CodecTables;
use d2r_core::collection_catalogue::{Catalogue, search_names};

use crate::collection::catalogue_dto::{CatalogueKind, CatalogueMatch};
use crate::collection::collection_dto::{EntryPicture, EntryState};
use crate::collection::collection_service::with_socketed;
use crate::collection::collection_store::LoadedCollection;
use crate::scan::snapshot::Snapshot;
use crate::scan::stash_scan::units;

/// The entries of the catalogue of the mode of `snapshot` whose name in the language of the
/// items matches `text` ([`search_names`]), in the order of that search, with their copies in
/// `snapshot` and their state in `loaded`, the global collection of the mode.
pub(crate) fn search_catalogue(
    loaded: &LoadedCollection,
    snapshot: &Snapshot,
    text: &str,
) -> Vec<CatalogueMatch> {
    let kind = snapshot.game_mode.game_kind;
    let codec = CodecTables::game(kind);
    let copy_counts = copy_counts(snapshot);
    search_names(kind, text, snapshot.languages.items)
        .into_iter()
        .map(|found| {
            let entry = found.entry;
            let base = entry.code.as_deref().and_then(|code| codec.item(code));
            let copies = copy_counts.get(entry.key.as_str());
            CatalogueMatch {
                key: entry.key.clone(),
                kind: CatalogueKind::of(&entry.kind),
                name: found.name.to_owned(),
                base_name: found.base_name,
                picture: EntryPicture::of(entry, base),
                state: match loaded {
                    LoadedCollection::Started(collection) => Some(EntryState::of(
                        collection.find(&entry.key).is_some(),
                        copies.is_some(),
                    )),
                    LoadedCollection::NotStarted | LoadedCollection::Unreadable { .. } => None,
                },
                copy_count: copies.copied().unwrap_or(0),
            }
        })
        .collect()
}

/// The number of copies of each entry of the catalogue that `snapshot` holds, by key: the items
/// it lists, a stack of the materials tab counting its quantity. An entry held in a socket alone
/// is there, with 0 copies.
fn copy_counts(snapshot: &Snapshot) -> HashMap<&'static str, u64> {
    let catalogue = Catalogue::game(snapshot.game_mode.game_kind);
    let mut counts: HashMap<&str, u64> = HashMap::new();
    for record in snapshot.items.iter().map(|indexed| &indexed.record) {
        for (depth, item) in with_socketed(&record.item).into_iter().enumerate() {
            if let Some(key) = catalogue.key_of(item, snapshot.languages.items) {
                *counts.entry(key).or_default() += if depth == 0 { units(record) } else { 0 };
            }
        }
    }
    counts
}
