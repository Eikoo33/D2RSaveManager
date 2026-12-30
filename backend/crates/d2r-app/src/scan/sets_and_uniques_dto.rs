//! Sets and unique items, with the copies owned of each one.

use d2r_core::scan_labels::Location;
use d2r_game_data::codec_tables::Category;
use serde::Serialize;

use crate::scan::items_dto::OwnerKind;

/// A set, its items and, for each one, the copies owned.
#[derive(Debug, PartialEq, Serialize)]
pub struct SetInfo {
    /// Key of the set (`set` of the set items table).
    pub key: String,
    /// Name of the set, in the language of the items.
    pub name: String,
    /// Its items, in the order of the table.
    pub members: Vec<SetMember>,
}

/// An item of a set and its copies owned.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetMember {
    /// Identifier of the set item.
    pub id: i32,
    /// Its name, in the language of the items.
    pub name: String,
    /// Name of its base.
    pub base_name: String,
    /// Code of its base.
    pub code: String,
    /// Category of its base.
    pub category: Category,
    /// Label of the category.
    pub category_label: &'static str,
    /// Copies owned: active owners first, then by owner name.
    pub owners: Vec<SetOwner>,
}

/// A unique item and all its copies owned.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UniqueInfo {
    /// Identifier of the unique item.
    pub id: i32,
    /// Its name, that of its first copy.
    pub name: String,
    /// Name of the base of its first copy.
    pub base_name: String,
    /// Copies owned: active owners first, then by normalized owner name.
    pub owners: Vec<SetOwner>,
}

/// A runeword made in a base of a category, and all its copies owned.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunewordInfo {
    /// Its name, that of its first copy.
    pub name: String,
    /// Category of the base of its copies.
    pub category: Category,
    /// Label of the category, that of its first copy.
    pub category_label: &'static str,
    /// Copies owned: active owners first, then by normalized owner name.
    pub owners: Vec<SetOwner>,
}

/// A copy of a set item, of a unique or of a runeword: its owner (character or stash) and where it lies.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetOwner {
    /// Identifier of the item.
    pub item_id: String,
    /// `character` or `stash`.
    pub owner_type: OwnerKind,
    /// Identifier of the owner.
    pub owner_id: String,
    /// Name of the owner.
    pub owner_name: String,
    /// Class of the owner, none for a stash.
    pub owner_class: Option<String>,
    /// Archive folder of the owner, empty for the active ones.
    pub folder: String,
    /// The owner lies in an archive folder.
    pub archived: bool,
    /// Where the copy lies, written as its key.
    pub location: Location,
    /// Label of the location, in the interface language.
    pub location_label: String,
}

#[cfg(test)]
mod tests {
    use d2r_core::scan_labels::Location;
    use d2r_game_data::codec_tables::Category;
    use d2r_test_tag::tag;

    use super::{RunewordInfo, SetInfo, SetMember, SetOwner, UniqueInfo};
    use crate::scan::items_dto::OwnerKind;

    fn stash_owner() -> SetOwner {
        SetOwner {
            item_id: "/ModernSharedStashSoftCoreV2.d2i#1".to_owned(),
            owner_type: OwnerKind::Stash,
            owner_id: "/ModernSharedStashSoftCoreV2.d2i".to_owned(),
            owner_name: "Shared stash SC".to_owned(),
            owner_class: None,
            folder: String::new(),
            archived: false,
            location: Location::StashTab(1),
            location_label: "Tab 1".to_owned(),
        }
    }

    const STASH_OWNER: &str = r#"{"itemId":"/ModernSharedStashSoftCoreV2.d2i#1","ownerType":"stash","ownerId":"/ModernSharedStashSoftCoreV2.d2i","ownerName":"Shared stash SC","ownerClass":null,"folder":"","archived":false,"location":"stash-tab-1","locationLabel":"Tab 1"}"#;

    #[tag(unit)]
    #[test]
    fn an_owned_copy_is_written_with_the_names_of_the_api() {
        // golden `api/en/unique-275.json`
        assert_eq!(
            serde_json::to_string(&stash_owner()).expect("serializable"),
            STASH_OWNER
        );
        let archived = SetOwner {
            item_id: "Archive/Lydia#23".to_owned(),
            owner_type: OwnerKind::Character,
            owner_id: "Archive/Lydia".to_owned(),
            owner_name: "Lydia".to_owned(),
            owner_class: Some("Amazon".to_owned()),
            folder: "Archive".to_owned(),
            archived: true,
            location: Location::Equipped(7),
            location_label: "Equipped \u{2014} Left ring".to_owned(),
        };
        assert_eq!(
            serde_json::to_string(&archived).expect("serializable"),
            "{\"itemId\":\"Archive/Lydia#23\",\"ownerType\":\"character\",\"ownerId\":\"Archive/Lydia\",\"ownerName\":\"Lydia\",\"ownerClass\":\"Amazon\",\"folder\":\"Archive\",\"archived\":true,\"location\":\"equipped\",\"locationLabel\":\"Equipped \u{2014} Left ring\"}"
        );
    }

    #[tag(unit)]
    #[test]
    fn a_unique_is_written_with_the_names_of_the_api() {
        // golden `api/en/unique-275.json`
        let unique = UniqueInfo {
            id: 275,
            name: "Raven Frost".to_owned(),
            base_name: "Ring".to_owned(),
            owners: vec![stash_owner()],
        };
        assert_eq!(
            serde_json::to_string(&unique).expect("serializable"),
            format!(
                r#"{{"id":275,"name":"Raven Frost","baseName":"Ring","owners":[{STASH_OWNER}]}}"#
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn a_runeword_is_written_with_the_names_of_the_api() {
        // golden `api/en/runeword-Fortitude-tors.json`
        let runeword = RunewordInfo {
            name: "Fortitude".to_owned(),
            category: Category::BodyArmor,
            category_label: "Body armor",
            owners: vec![stash_owner()],
        };
        assert_eq!(
            serde_json::to_string(&runeword).expect("serializable"),
            format!(
                r#"{{"name":"Fortitude","category":"tors","categoryLabel":"Body armor","owners":[{STASH_OWNER}]}}"#
            )
        );
    }

    fn member() -> SetMember {
        SetMember {
            id: 91,
            name: "M'avina's Embrace".to_owned(),
            base_name: "Kraken Shell".to_owned(),
            code: "uld".to_owned(),
            category: Category::BodyArmor,
            category_label: "Body armor",
            owners: vec![stash_owner()],
        }
    }

    const MEMBER: &str = r#"{"id":91,"name":"M'avina's Embrace","baseName":"Kraken Shell","code":"uld","category":"tors","categoryLabel":"Body armor","owners":[STASH_OWNER]}"#;

    #[tag(unit)]
    #[test]
    fn a_set_member_is_written_with_the_names_of_the_api() {
        // golden `api/en/set-Mavina.json`
        assert_eq!(
            serde_json::to_string(&member()).expect("serializable"),
            MEMBER.replace("STASH_OWNER", STASH_OWNER)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_set_is_written_with_the_names_of_the_api() {
        // golden `api/en/set-Mavina.json`
        let set = SetInfo {
            key: "M'avina's Battle Hymn".to_owned(),
            name: "M'avina's Battle Hymn".to_owned(),
            members: vec![member()],
        };
        assert_eq!(
            serde_json::to_string(&set).expect("serializable"),
            format!(
                r#"{{"key":"M'avina's Battle Hymn","name":"M'avina's Battle Hymn","members":[{}]}}"#,
                MEMBER.replace("STASH_OWNER", STASH_OWNER)
            )
        );
    }
}
