//! Columns of the export: the headers of a sheet and the row of an item, as text.

use d2r_core::describe::described_item::DescribedItem;
use d2r_core::translations;
use d2r_game_data::language::Language;

use crate::scan::items_dto::ItemRecord;

/// Keys of the headers, in the order of the columns.
const HEADERS: [&str; 14] = [
    "export.column.name",
    "export.column.quality",
    "export.column.baseType",
    "export.column.category",
    "export.column.owner",
    "export.column.folder",
    "export.column.archived",
    "export.column.location",
    "export.column.itemLevel",
    "export.column.requiredLevel",
    "export.column.defense",
    "export.column.sockets",
    "export.column.ethereal",
    "export.column.properties",
];

/// Headers of the columns, in `language` (the interface language).
pub fn headers(language: Language) -> Vec<String> {
    HEADERS
        .iter()
        .map(|key| translations::text(language, key).to_owned())
        .collect()
}

/// Row of `record`, one cell per header, in the order of [`headers`].
pub fn row(record: &ItemRecord, language: Language) -> Vec<String> {
    let item = &record.item;
    // the runes of a runeword are left out: its properties already hold those of the runeword
    let socketed_items: &[DescribedItem] = if item.runeword { &[] } else { &item.socketed };
    let properties: Vec<String> = item
        .properties
        .iter()
        .chain(&item.set_bonuses)
        .cloned()
        .chain(socketed_items.iter().map(socketed))
        .collect();
    vec![
        item.name.clone(),
        item.quality_label.to_owned(),
        item.base_name.clone(),
        item.category_label.to_owned(),
        record.owner_name.clone(),
        record.folder.clone(),
        yes_no(record.archived, language),
        record.location_label.clone(),
        item.item_level.to_string(),
        cell(item.level_req),
        cell(item.defense),
        cell(Some(item.sockets).filter(|&sockets| sockets > 0)),
        yes_no(item.ethereal, language),
        properties.join(" | "),
    ]
}

/// `<name>: <properties>` of an item socketed in another, its name alone without properties.
fn socketed(item: &DescribedItem) -> String {
    if item.properties.is_empty() {
        item.name.clone()
    } else {
        format!("{}: {}", item.name, item.properties.join(", "))
    }
}

/// Digits of `number`, an empty cell without number.
fn cell(number: Option<impl ToString>) -> String {
    number.map(|number| number.to_string()).unwrap_or_default()
}

/// `yes` or `no` in `language`.
fn yes_no(value: bool, language: Language) -> String {
    let key = if value { "export.yes" } else { "export.no" };
    translations::text(language, key).to_owned()
}

#[cfg(test)]
mod tests {
    use d2r_core::describe::described_item::DescribedItem;
    use d2r_core::describe::item_describer::ItemDescriber;
    use d2r_core::scan_labels::Location;
    use d2r_game_data::game_kind::GameKind;
    use d2r_game_data::language::Language::{En, Fr};
    use d2r_save::item::Item;
    use d2r_test_tag::tag;

    use super::{headers, row};
    use crate::scan::items_dto::{ContentHash, ItemRecord, OwnerKind};

    /// Record of a Hand Axe held by Azula, whose description is given by `describe`.
    fn record(describe: impl FnOnce(&mut DescribedItem)) -> ItemRecord {
        let mut item = ItemDescriber::game(GameKind::Warlock).describe_item(
            &Item {
                code: "hax".to_owned(),
                ..Item::new(0)
            },
            95,
            En,
        );
        describe(&mut item);
        ItemRecord {
            id: "Mules/Azula#4".to_owned(),
            item,
            owner_type: OwnerKind::Character,
            owner_id: "Mules/Azula".to_owned(),
            owner_name: "Azula".to_owned(),
            owner_class: Some("Warlock".to_owned()),
            owner_class_id: Some(7),
            folder: "Mules".to_owned(),
            archived: true,
            location: Location::Inventory,
            location_label: "Inventaire".to_owned(),
            x: 2,
            y: 3,
            content_hash: ContentHash(0),
            compact: false,
            duplicate_id: false,
        }
    }

    #[tag(unit)]
    #[test]
    fn the_headers_are_in_the_language_asked_for() {
        assert_eq!(
            headers(En),
            [
                "Name",
                "Quality",
                "Base type",
                "Category",
                "Owner",
                "Folder",
                "Archived",
                "Location",
                "Item level",
                "Required level",
                "Defense",
                "Sockets",
                "Ethereal",
                "Properties",
            ]
        );
        assert_eq!(
            headers(Fr),
            [
                "Nom",
                "Qualité",
                "Type de base",
                "Catégorie",
                "Propriétaire",
                "Dossier",
                "Archivé",
                "Emplacement",
                "Niveau de l'objet",
                "Niveau requis",
                "Défense",
                "Châsses",
                "Éthéré",
                "Propriétés",
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_row_holds_the_item_its_owner_and_its_properties_in_the_order_of_the_headers() {
        let record = record(|item| {
            item.name = "Harlequin Crest".to_owned();
            item.quality_label = "Unique";
            item.base_name = "Shako".to_owned();
            item.category_label = "Helms";
            item.item_level = 87;
            item.level_req = Some(62);
            item.defense = Some(141);
            item.sockets = 1;
            item.ethereal = true;
            item.properties = vec!["+2 to All Skills".to_owned(), "+1 to Life".to_owned()];
            item.set_bonuses = vec!["+10 to Strength".to_owned()];
        });
        assert_eq!(
            row(&record, En),
            [
                "Harlequin Crest",
                "Unique",
                "Shako",
                "Helms",
                "Azula",
                "Mules",
                "Yes",
                "Inventaire",
                "87",
                "62",
                "141",
                "1",
                "Yes",
                "+2 to All Skills | +1 to Life | +10 to Strength",
            ]
        );
    }

    /// Item of base `code` named `name`, with `properties`, as socketed in another item.
    fn socketed(code: &str, name: &str, properties: &[&str]) -> DescribedItem {
        let mut item = ItemDescriber::game(GameKind::Warlock).describe_item(
            &Item {
                code: code.to_owned(),
                ..Item::new(0)
            },
            95,
            En,
        );
        item.name = name.to_owned();
        item.properties = properties
            .iter()
            .map(|&property| property.to_owned())
            .collect();
        item
    }

    #[tag(unit)]
    #[test]
    fn the_socketed_gems_and_jewels_follow_the_set_bonuses_in_the_properties_cell() {
        let record = record(|item| {
            item.properties = vec!["+2 to All Skills".to_owned(), "+1 to Life".to_owned()];
            item.set_bonuses = vec!["+10 to Strength".to_owned()];
            item.socketed = vec![
                socketed("gpy", "Perfect Topaz", &[]),
                socketed(
                    "jew",
                    "Rainbow Facet",
                    &["+5% to Fire Skill Damage", "-5% to Enemy Fire Resistance"],
                ),
            ];
        });
        assert_eq!(
            row(&record, En)[13],
            "+2 to All Skills | +1 to Life | +10 to Strength | Perfect Topaz \
             | Rainbow Facet: +5% to Fire Skill Damage, -5% to Enemy Fire Resistance"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_runes_of_a_runeword_are_not_repeated_after_its_properties() {
        let record = record(|item| {
            item.runeword = true;
            item.properties = vec!["+75% Damage to Undead".to_owned()];
            item.socketed = vec![socketed("r28", "Pul Rune", &[])];
        });
        assert_eq!(row(&record, En)[13], "+75% Damage to Undead");
    }

    #[tag(unit)]
    #[test]
    fn an_absent_value_gives_an_empty_cell_and_a_false_flag_a_no() {
        let mut record = record(|item| {
            item.name = "Hachette".to_owned();
            item.quality_label = "Normal";
            item.base_name = "Hachette".to_owned();
            item.category_label = "Haches";
            item.item_level = 12;
            item.level_req = None;
            item.defense = None;
            item.sockets = 0;
            item.ethereal = false;
            item.properties = Vec::new();
            item.set_bonuses = Vec::new();
        });
        record.folder = String::new();
        record.archived = false;
        assert_eq!(
            row(&record, Fr),
            [
                "Hachette",
                "Normal",
                "Hachette",
                "Haches",
                "Azula",
                "",
                "Non",
                "Inventaire",
                "12",
                "",
                "",
                "",
                "Non",
                "",
            ]
        );
    }
}
