//! Characters present in several folders of the saves, whatever their game mode: the same name,
//! regardless of case, in the active characters and in archive folders, or in several archive
//! folders.

use crate::save_files::eq_ignore_case;
use crate::scan::item_id::OwnerId;
use crate::scan::saves_dto::CharacterInfo;

/// Gives each of `characters` the other folders that hold a character of the same name
/// (`CharacterInfo.homonym_folders`), found among `every_character`, the characters of every
/// game mode in the order of the scan, in that order.
pub(crate) fn mark_homonyms(characters: &mut [CharacterInfo], every_character: &[OwnerId]) {
    for character in characters {
        character.homonym_folders = every_character
            .iter()
            .filter(|other| {
                other.folder != character.folder && eq_ignore_case(&other.name, &character.name)
            })
            .map(|other| other.folder.clone())
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::mark_homonyms;
    use crate::scan::item_id::OwnerId;
    use crate::scan::saves_dto::CharacterInfo;
    use crate::time::timestamp::Timestamp;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;

    /// The character `name` of `folder`.
    fn character(folder: &str, name: &str) -> CharacterInfo {
        CharacterInfo {
            id: format!("{folder}/{name}"),
            name: name.to_owned(),
            folder: folder.to_owned(),
            archived: !folder.is_empty(),
            class_id: 4,
            class_name: "Barbarian".to_owned(),
            level: 1,
            hardcore: false,
            dead: false,
            ladder: false,
            game_version: 2,
            game_version_label: String::new(),
            game_kind: Some(GameKind::Expansion),
            save_version: 105,
            last_modified: Timestamp::from_millis(0),
            gold: 0,
            stash_gold: 0,
            item_count: 0,
            files: vec![format!("{name}.d2s")],
            error: None,
            has_cube: false,
            has_mercenary: false,
            homonym_folders: Vec::new(),
        }
    }

    /// The character `name` of `folder`, as the scan finds it.
    fn owner(folder: &str, name: &str) -> OwnerId {
        OwnerId {
            folder: folder.to_owned(),
            name: name.to_owned(),
        }
    }

    /// The homonym folders of `characters`, the only characters found, once marked, character
    /// by character.
    fn marked(mut characters: Vec<CharacterInfo>) -> Vec<Vec<String>> {
        let every_character: Vec<OwnerId> = characters
            .iter()
            .map(|character| owner(&character.folder, &character.name))
            .collect();
        mark_homonyms(&mut characters, &every_character);
        characters
            .into_iter()
            .map(|character| character.homonym_folders)
            .collect()
    }

    #[tag(unit)]
    #[test]
    fn a_unique_name_has_no_homonym_folder() {
        assert_eq!(
            marked(vec![character("", "Azula"), character("Mules", "Toto")]),
            [Vec::<String>::new(), Vec::new()]
        );
    }

    #[tag(unit)]
    #[test]
    fn two_copies_of_a_name_regardless_of_case_name_the_folder_of_each_other() {
        assert_eq!(
            marked(vec![
                character("", "Eikar"),
                character("", "Azula"),
                character("Mules", "eikar"),
            ]),
            [vec!["Mules".to_owned()], Vec::new(), vec![String::new()]]
        );
    }

    #[tag(unit)]
    #[test]
    fn three_copies_name_the_two_other_folders_in_the_order_of_the_scan() {
        assert_eq!(
            marked(vec![
                character("", "Eikar"),
                character("Mules", "EIKAR"),
                character("Old", "eikar"),
            ]),
            [
                vec!["Mules".to_owned(), "Old".to_owned()],
                vec![String::new(), "Old".to_owned()],
                vec![String::new(), "Mules".to_owned()],
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_character_of_another_mode_not_listed_is_a_homonym_all_the_same() {
        let mut characters = vec![character("", "Eikar"), character("Mules", "Azula")];
        mark_homonyms(
            &mut characters,
            &[
                owner("", "Eikar"),
                owner("Hardcore", "eikar"),
                owner("Mules", "Azula"),
                owner("Old", "Azula"),
            ],
        );
        assert_eq!(characters[0].homonym_folders, ["Hardcore"]);
        assert_eq!(characters[1].homonym_folders, ["Old"]);
    }
}
