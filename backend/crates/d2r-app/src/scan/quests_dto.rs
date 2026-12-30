//! Quests and waypoints of a character, by act (RG-QUE-01).

use d2r_core::quest_status::{QuestStatus, quest_status};
use d2r_game_data::language::Language;
use d2r_game_data::quest_names::{
    QUEST_COUNT, WAYPOINT_COUNT, quest_act_number, quest_name, waypoint_act, waypoint_name,
};
use serde::Serialize;

/// The quests and waypoints of an act, in the three difficulties.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct QuestAct {
    /// The act, 1 to 5.
    pub act: u8,
    /// Its quests, in save order.
    pub quests: Vec<QuestLine>,
    /// Its waypoints, in the bit order of the save.
    pub waypoints: Vec<WaypointLine>,
}

/// A quest, in the three difficulties.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct QuestLine {
    /// Stable key `a<act>q<number>` (`a1q1` … `a5q6`, save order).
    pub id: String,
    /// Its title, in the interface language.
    pub name: String,
    /// Its state and reward in Normal, Nightmare and Hell.
    pub difficulties: [QuestStatus; 3],
}

/// A waypoint, in the three difficulties.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct WaypointLine {
    /// Name of its area, in the interface language.
    pub name: String,
    /// Active in Normal, Nightmare and Hell.
    pub active: [bool; 3],
}

impl QuestAct {
    /// The five acts of a character from its quest words and active waypoints by difficulty
    /// (Normal, Nightmare, Hell), named in `language`.
    pub fn all(
        quests: &[[u16; QUEST_COUNT]; 3],
        waypoints: &[[bool; WAYPOINT_COUNT]; 3],
        language: Language,
    ) -> Vec<QuestAct> {
        (1..=5)
            .map(|act| QuestAct {
                act,
                quests: (0..QUEST_COUNT)
                    .filter(|&index| quest_act_number(index).0 == act)
                    .map(|index| {
                        let (_, number) = quest_act_number(index);
                        QuestLine {
                            id: format!("a{act}q{number}"),
                            name: quest_name(index, language).to_owned(),
                            difficulties: quests
                                .map(|difficulty| quest_status(index, difficulty[index])),
                        }
                    })
                    .collect(),
                waypoints: (0..WAYPOINT_COUNT)
                    .filter(|&index| waypoint_act(index) == act)
                    .map(|index| WaypointLine {
                        name: waypoint_name(index, language).to_owned(),
                        active: waypoints.map(|difficulty| difficulty[index]),
                    })
                    .collect(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use d2r_core::quest_status::{QuestReward, QuestState, QuestStatus};
    use d2r_game_data::language::Language;
    use d2r_game_data::quest_names::{QUEST_COUNT, WAYPOINT_COUNT};
    use d2r_test_tag::tag;

    use super::{QuestAct, QuestLine, WaypointLine};

    const NOT_STARTED: QuestStatus = QuestStatus {
        state: QuestState::NotStarted,
        reward: None,
    };

    #[tag(unit)]
    #[test]
    fn a_quest_act_is_written_with_the_names_of_the_api() {
        let act = QuestAct {
            act: 1,
            quests: vec![QuestLine {
                id: "a1q3".to_owned(),
                name: "Tools of the Trade".to_owned(),
                difficulties: [
                    QuestStatus {
                        state: QuestState::Done,
                        reward: Some(QuestReward::Imbue),
                    },
                    QuestStatus {
                        state: QuestState::Started,
                        reward: None,
                    },
                    NOT_STARTED,
                ],
            }],
            waypoints: vec![WaypointLine {
                name: "Cold Plains".to_owned(),
                active: [true, false, false],
            }],
        };
        assert_eq!(
            serde_json::to_string(&act).expect("serializable"),
            r#"{"act":1,"quests":[{"id":"a1q3","name":"Tools of the Trade","difficulties":[{"state":"done","reward":"imbue"},{"state":"started","reward":null},{"state":"notStarted","reward":null}]}],"waypoints":[{"name":"Cold Plains","active":[true,false,false]}]}"#
        );
    }

    /// No quest started, no waypoint active.
    fn nothing() -> ([[u16; QUEST_COUNT]; 3], [[bool; WAYPOINT_COUNT]; 3]) {
        ([[0; QUEST_COUNT]; 3], [[false; WAYPOINT_COUNT]; 3])
    }

    #[tag(unit)]
    #[test]
    fn the_quests_and_waypoints_are_split_into_the_five_acts_in_save_order() {
        let (quests, waypoints) = nothing();
        let acts = QuestAct::all(&quests, &waypoints, Language::En);
        let summary: Vec<(u8, Vec<&str>, Vec<&str>)> = acts
            .iter()
            .map(|act| {
                (
                    act.act,
                    act.quests.iter().map(|quest| quest.id.as_str()).collect(),
                    act.waypoints
                        .iter()
                        .map(|waypoint| waypoint.name.as_str())
                        .collect(),
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                (
                    1,
                    vec!["a1q1", "a1q2", "a1q3", "a1q4", "a1q5", "a1q6"],
                    vec![
                        "Rogue Encampment",
                        "Cold Plains",
                        "Stony Field",
                        "Dark Wood",
                        "Black Marsh",
                        "Outer Cloister",
                        "Jail Level 1",
                        "Inner Cloister",
                        "Catacombs Level 2",
                    ]
                ),
                (
                    2,
                    vec!["a2q1", "a2q2", "a2q3", "a2q4", "a2q5", "a2q6"],
                    vec![
                        "Lut Gholein",
                        "Sewers Level 2",
                        "Dry Hills",
                        "Halls of the Dead Level 2",
                        "Far Oasis",
                        "Lost City",
                        "Palace Cellar Level 1",
                        "Arcane Sanctuary",
                        "Canyon of the Magi",
                    ]
                ),
                (
                    3,
                    vec!["a3q1", "a3q2", "a3q3", "a3q4", "a3q5", "a3q6"],
                    vec![
                        "Kurast Docks",
                        "Spider Forest",
                        "Great Marsh",
                        "Flayer Jungle",
                        "Lower Kurast",
                        "Kurast Bazaar",
                        "Upper Kurast",
                        "Travincal",
                        "Durance of Hate Level 2",
                    ]
                ),
                (
                    4,
                    vec!["a4q1", "a4q2", "a4q3"],
                    vec![
                        "The Pandemonium Fortress",
                        "City of the Damned",
                        "River of Flame",
                    ]
                ),
                (
                    5,
                    vec!["a5q1", "a5q2", "a5q3", "a5q4", "a5q5", "a5q6"],
                    vec![
                        "Harrogath",
                        "Frigid Highlands",
                        "Arreat Plateau",
                        "Crystalline Passage",
                        "Halls of Pain",
                        "Glacial Trail",
                        "Frozen Tundra",
                        "The Ancients' Way",
                        "Worldstone Keep Level 2",
                    ]
                ),
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn each_quest_has_its_name_and_its_status_in_each_difficulty() {
        let (mut quests, waypoints) = nothing();
        // Tools of the Trade: requirements met in Normal, received in Hell
        quests[0][2] = 0x0002;
        quests[2][2] = 0x0004;
        let acts = QuestAct::all(&quests, &waypoints, Language::En);
        assert_eq!(
            acts[0].quests[2],
            QuestLine {
                id: "a1q3".to_owned(),
                name: "Tools of the Trade".to_owned(),
                difficulties: [
                    QuestStatus {
                        state: QuestState::Done,
                        reward: Some(QuestReward::Imbue),
                    },
                    NOT_STARTED,
                    QuestStatus {
                        state: QuestState::Started,
                        reward: None,
                    },
                ],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn each_waypoint_is_active_or_not_in_each_difficulty() {
        let (quests, mut waypoints) = nothing();
        // River of Flame (bit 29): Nightmare and Hell
        waypoints[1][29] = true;
        waypoints[2][29] = true;
        let acts = QuestAct::all(&quests, &waypoints, Language::En);
        assert_eq!(
            acts[3].waypoints[2],
            WaypointLine {
                name: "River of Flame".to_owned(),
                active: [false, true, true],
            }
        );
    }

    #[tag(unit)]
    #[test]
    fn the_names_are_in_the_given_language() {
        let (quests, waypoints) = nothing();
        let acts = QuestAct::all(&quests, &waypoints, Language::Fr);
        assert_eq!(
            (
                acts[0].quests[0].name.as_str(),
                acts[0].waypoints[0].name.as_str()
            ),
            ("Le repaire du Mal", "Le Camp des Rogues")
        );
    }
}
