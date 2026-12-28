//! A reference of the buffer as the API names it, to remove it:
//! `<folder>/<file>|<list>|<start>-<end>|<identifier>|<hash>` (`|` cannot appear in a Windows
//! file name). The list is `character`, `mercenary` or `tab<index>` (index of the tab in the
//! file, from 0, all the tabs counted), the identifier `-` for an item without one, the hash
//! 16 hexadecimal digits. The name of the item is left out: it is not part of what designates
//! the reference.

use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};

use crate::item_move::move_request::parse_content_hash;

/// The key of `reference` in the API.
pub fn reference_key(reference: &ItemReference) -> String {
    let list = match reference.place.list {
        ItemList::Character => "character".to_owned(),
        ItemList::Mercenary => "mercenary".to_owned(),
        ItemList::StashTab(index) => format!("tab{index}"),
    };
    let identifier = reference
        .identifier
        .map_or_else(|| "-".to_owned(), |identifier| identifier.to_string());
    format!(
        "{}/{}|{list}|{}-{}|{identifier}|{:016x}",
        reference.file.folder,
        reference.file.name,
        reference.place.byte_range.start,
        reference.place.byte_range.end,
        reference.hash
    )
}

/// The reference named by `key`, its name empty; `None` if `key` does not name a reference.
pub fn parse_reference_key(key: &str) -> Option<ItemReference> {
    let [file, list, range, identifier, hash] =
        key.split('|').collect::<Vec<_>>().try_into().ok()?;
    let (folder, name) = file.rsplit_once('/')?;
    if name.is_empty() {
        return None;
    }
    let list = match list {
        "character" => ItemList::Character,
        "mercenary" => ItemList::Mercenary,
        _ => ItemList::StashTab(decimal(list.strip_prefix("tab")?)?),
    };
    let (start, end) = range.split_once('-')?;
    let identifier = match identifier {
        "-" => None,
        _ => Some(decimal(identifier)?),
    };
    Some(ItemReference {
        file: SaveFile {
            folder: folder.to_owned(),
            name: name.to_owned(),
        },
        place: ItemPlace {
            list,
            byte_range: decimal(start)?..decimal(end)?,
        },
        identifier,
        hash: parse_content_hash(hash).ok()?,
        name: String::new(),
    })
}

/// The number written in decimal digits only (no sign), `None` otherwise or out of range.
fn decimal<T: std::str::FromStr>(text: &str) -> Option<T> {
    if text.bytes().all(|byte| byte.is_ascii_digit()) {
        text.parse().ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::move_buffer::{ItemList, ItemPlace, ItemReference, SaveFile};
    use d2r_test_tag::tag;

    use super::{parse_reference_key, reference_key};

    /// A reference of the list `list` of `folder/name`, at `start..end`.
    fn reference(
        folder: &str,
        name: &str,
        list: ItemList,
        (start, end): (usize, usize),
        identifier: Option<u32>,
        hash: u64,
    ) -> ItemReference {
        ItemReference {
            file: SaveFile {
                folder: folder.to_owned(),
                name: name.to_owned(),
            },
            place: ItemPlace {
                list,
                byte_range: start..end,
            },
            identifier,
            hash,
            name: String::new(),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_reference_is_keyed_by_its_file_list_bytes_identifier_and_hash() {
        let cases = [
            (
                reference(
                    "",
                    "Eikar.d2s",
                    ItemList::Character,
                    (1234, 1290),
                    Some(3_141_592_653),
                    0xe831_20ae_ac99_aa76,
                ),
                "/Eikar.d2s|character|1234-1290|3141592653|e83120aeac99aa76",
            ),
            (
                reference(
                    "Archive",
                    "Lydia.d2s",
                    ItemList::Mercenary,
                    (10, 24),
                    None,
                    0xab,
                ),
                "Archive/Lydia.d2s|mercenary|10-24|-|00000000000000ab",
            ),
            (
                reference(
                    "",
                    "Shared.d2i",
                    ItemList::StashTab(3),
                    (0, 9),
                    Some(0),
                    u64::MAX,
                ),
                "/Shared.d2i|tab3|0-9|0|ffffffffffffffff",
            ),
        ];
        for (reference, key) in cases {
            assert_eq!(reference_key(&reference), key);
            assert_eq!(parse_reference_key(key), Some(reference), "{key}");
        }
    }

    #[tag(unit)]
    #[test]
    fn the_name_of_the_item_is_not_part_of_the_key() {
        let mut named = reference("", "Eikar.d2s", ItemList::Character, (0, 9), None, 1);
        named.name = "Shako".to_owned();
        assert_eq!(
            reference_key(&named),
            "/Eikar.d2s|character|0-9|-|0000000000000001"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_hash_may_be_written_in_upper_case() {
        assert_eq!(
            parse_reference_key("/Eikar.d2s|character|0-9|-|00000000000000AB"),
            Some(reference(
                "",
                "Eikar.d2s",
                ItemList::Character,
                (0, 9),
                None,
                0xab
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn what_is_not_a_reference_key_is_refused() {
        for key in [
            "",
            "nope",
            "/Eikar.d2s|character|0-9|-",
            "/Eikar.d2s|character|0-9|-|0000000000000001|x",
            "Eikar.d2s|character|0-9|-|0000000000000001",
            "/|character|0-9|-|0000000000000001",
            "/Eikar.d2s|belt|0-9|-|0000000000000001",
            "/Eikar.d2s|tab|0-9|-|0000000000000001",
            "/Eikar.d2s|tabx|0-9|-|0000000000000001",
            "/Eikar.d2s|tab+1|0-9|-|0000000000000001",
            "/Eikar.d2s|character|09|-|0000000000000001",
            "/Eikar.d2s|character|-9|-|0000000000000001",
            "/Eikar.d2s|character|0-|-|0000000000000001",
            "/Eikar.d2s|character|+0-9|-|0000000000000001",
            "/Eikar.d2s|character|0-+9|-|0000000000000001",
            "/Eikar.d2s|character|0-9||0000000000000001",
            "/Eikar.d2s|character|0-9|+1|0000000000000001",
            "/Eikar.d2s|character|0-9|4294967296|0000000000000001",
            "/Eikar.d2s|character|0-9|-|1",
            "/Eikar.d2s|character|0-9|-|000000000000000g",
        ] {
            assert_eq!(parse_reference_key(key), None, "{key}");
        }
    }
}
