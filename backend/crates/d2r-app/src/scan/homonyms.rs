//! Characters present in several folders of the saves: the same name, regardless of case, in
//! the active characters and in archive folders, or in several archive folders.

use crate::models::saves::CharacterInfo;
use crate::scan::save_files::eq_ignore_case;

/// Gives each of `characters`, listed in the order of the scan, the other folders that hold a
/// character of the same name (`CharacterInfo.homonym_folders`), in that order.
pub(crate) fn mark_homonyms(characters: &mut [CharacterInfo]) {
    let folders: Vec<Vec<String>> = characters
        .iter()
        .map(|character| {
            characters
                .iter()
                .filter(|other| {
                    other.folder != character.folder && eq_ignore_case(&other.name, &character.name)
                })
                .map(|other| other.folder.clone())
                .collect()
        })
        .collect();
    for (character, folders) in characters.iter_mut().zip(folders) {
        character.homonym_folders = folders;
    }
}

#[cfg(test)]
mod tests {
    use super::mark_homonyms;
    use crate::models::saves::CharacterInfo;
    use crate::time::timestamp::Timestamp;
    use d2r_core::game_mode::GameKind;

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
            expansion: true,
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

    /// The homonym folders of `characters`, once marked, character by character.
    fn marked(mut characters: Vec<CharacterInfo>) -> Vec<Vec<String>> {
        mark_homonyms(&mut characters);
        characters
            .into_iter()
            .map(|character| character.homonym_folders)
            .collect()
    }

    #[test]
    fn a_unique_name_has_no_homonym_folder() {
        assert_eq!(
            marked(vec![character("", "Azula"), character("Mules", "Toto")]),
            [Vec::<String>::new(), Vec::new()]
        );
    }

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
}
