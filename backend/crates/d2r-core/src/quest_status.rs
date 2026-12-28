//! State and reward of a quest from its saved 16-bit word (quests section `Woo!` of a `.d2s`).
//!
//! Bits of a quest word, from the d2s library (dschu012/d2s, `src/d2/types.ts` and
//! `src/d2/versions/default_header.ts`, `_readQuest`).

use serde::Serialize;

/// Bit 0: the quest is completed, its reward received.
pub const COMPLETED: u16 = 0x0001;
/// Bit 1: the requirements of the quest are met, its reward not collected yet.
pub const REQUIREMENTS_MET: u16 = 0x0002;
/// Bit 2: the quest was received.
pub const RECEIVED: u16 = 0x0004;
/// Bit 12: the quest is closed.
pub const CLOSED: u16 = 0x1000;
/// Bit 13: the quest was done in the current game.
pub const DONE_IN_CURRENT_GAME: u16 = 0x2000;
/// Bit 7 of Prison of Ice: Anya's scroll of resistance was read.
pub const SCROLL_READ: u16 = 0x0080;

/// Index of Tools of the Trade (act I, Charsi's imbue), in save order.
pub const TOOLS_OF_THE_TRADE: usize = 2;
/// Index of Siege on Harrogath (act V, Larzuk's socket), in save order.
pub const SIEGE_ON_HARROGATH: usize = 21;
/// Index of Prison of Ice (act V, Anya's scroll of resistance), in save order.
pub const PRISON_OF_ICE: usize = 23;
/// Index of Betrayal of Harrogath (act V, Anya's personalization), in save order.
pub const BETRAYAL_OF_HARROGATH: usize = 24;

/// State of a quest in a difficulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum QuestState {
    /// Completed or requirements met (bit 0 or bit 1).
    Done,
    /// Some bit set, but neither bit 0 nor bit 1.
    Started,
    /// Word 0.
    NotStarted,
}

/// Reward of a quest not collected yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum QuestReward {
    /// A reward to collect from the quest giver.
    Pending,
    /// Charsi's imbue (Tools of the Trade).
    Imbue,
    /// Larzuk's socket (Siege on Harrogath).
    Socket,
    /// Anya's scroll of resistance not read (Prison of Ice).
    Scroll,
    /// Anya's personalization of an item (Betrayal of Harrogath).
    Personalize,
}

/// State and reward of a quest in a difficulty.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct QuestStatus {
    /// State of the quest.
    pub state: QuestState,
    /// Reward not collected yet, `None` if there is none.
    pub reward: Option<QuestReward>,
}

/// State and reward of the quest of index `index` (0 to 26, in save order) from its word.
pub fn quest_status(index: usize, word: u16) -> QuestStatus {
    QuestStatus {
        state: quest_state(word),
        reward: quest_reward(index, word),
    }
}

/// State of a quest from its word: done if bit 0 or bit 1 is set, started if another bit is.
fn quest_state(word: u16) -> QuestState {
    if word & COMPLETED != 0 || word & REQUIREMENTS_MET != 0 {
        QuestState::Done
    } else if word != 0 {
        QuestState::Started
    } else {
        QuestState::NotStarted
    }
}

/// Reward not collected yet of the quest of index `index` from its word.
fn quest_reward(index: usize, word: u16) -> Option<QuestReward> {
    let completed = word & COMPLETED != 0;
    if word & REQUIREMENTS_MET != 0 && !completed {
        return Some(match index {
            TOOLS_OF_THE_TRADE => QuestReward::Imbue,
            SIEGE_ON_HARROGATH => QuestReward::Socket,
            BETRAYAL_OF_HARROGATH => QuestReward::Personalize,
            _ => QuestReward::Pending,
        });
    }
    (index == PRISON_OF_ICE && completed && word & SCROLL_READ == 0).then_some(QuestReward::Scroll)
}

#[cfg(test)]
mod tests {
    use d2r_test_tag::tag;

    use super::*;

    fn status(state: QuestState, reward: Option<QuestReward>) -> QuestStatus {
        QuestStatus { state, reward }
    }

    #[tag(unit)]
    #[test]
    fn a_completed_word_is_done_without_reward() {
        assert_eq!(quest_status(0, 0x101d), status(QuestState::Done, None));
        assert_eq!(quest_status(5, 0x1001), status(QuestState::Done, None));
    }

    #[tag(unit)]
    #[test]
    fn a_word_without_bit_0_nor_1_is_started() {
        assert_eq!(quest_status(0, 0x000c), status(QuestState::Started, None));
    }

    #[tag(unit)]
    #[test]
    fn a_closed_or_current_game_word_without_bit_0_nor_1_is_started() {
        assert_eq!(quest_status(0, CLOSED), status(QuestState::Started, None));
        assert_eq!(
            quest_status(0, DONE_IN_CURRENT_GAME),
            status(QuestState::Started, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_zero_word_is_not_started() {
        assert_eq!(quest_status(0, 0), status(QuestState::NotStarted, None));
    }

    #[tag(unit)]
    #[test]
    fn tools_of_the_trade_with_requirements_met_has_the_imbue_to_collect() {
        assert_eq!(
            quest_status(TOOLS_OF_THE_TRADE, 0x804a),
            status(QuestState::Done, Some(QuestReward::Imbue))
        );
    }

    #[tag(unit)]
    #[test]
    fn siege_on_harrogath_with_requirements_met_has_the_socket_to_collect() {
        assert_eq!(
            quest_status(SIEGE_ON_HARROGATH, 0x8022),
            status(QuestState::Done, Some(QuestReward::Socket))
        );
    }

    #[tag(unit)]
    #[test]
    fn betrayal_of_harrogath_with_requirements_met_has_the_personalization_to_collect() {
        // Word of the reference save Eikar, Nightmare and Hell, act V quest 4.
        assert_eq!(
            quest_status(BETRAYAL_OF_HARROGATH, 0x801e),
            status(QuestState::Done, Some(QuestReward::Personalize))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_quest_next_to_betrayal_of_harrogath_with_the_same_word_has_a_pending_reward() {
        assert_eq!(
            quest_status(BETRAYAL_OF_HARROGATH + 1, 0x801e),
            status(QuestState::Done, Some(QuestReward::Pending))
        );
    }

    #[tag(unit)]
    #[test]
    fn another_quest_with_requirements_met_has_a_pending_reward() {
        assert_eq!(
            quest_status(0, REQUIREMENTS_MET),
            status(QuestState::Done, Some(QuestReward::Pending))
        );
    }

    #[tag(unit)]
    #[test]
    fn requirements_met_with_the_reward_received_has_no_reward() {
        assert_eq!(
            quest_status(TOOLS_OF_THE_TRADE, COMPLETED | REQUIREMENTS_MET),
            status(QuestState::Done, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn prison_of_ice_done_with_the_scroll_read_has_no_reward() {
        assert_eq!(
            quest_status(PRISON_OF_ICE, 0x1789),
            status(QuestState::Done, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn prison_of_ice_done_with_the_scroll_unread_has_the_scroll_to_read() {
        assert_eq!(
            quest_status(PRISON_OF_ICE, 0x1789 & !SCROLL_READ),
            status(QuestState::Done, Some(QuestReward::Scroll))
        );
    }

    #[tag(unit)]
    #[test]
    fn prison_of_ice_not_completed_has_no_scroll() {
        assert_eq!(
            quest_status(PRISON_OF_ICE, RECEIVED),
            status(QuestState::Started, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_completed_quest_other_than_prison_of_ice_has_no_scroll() {
        assert_eq!(quest_status(22, COMPLETED), status(QuestState::Done, None));
    }

    #[tag(unit)]
    #[test]
    fn the_status_serializes_in_camel_case() {
        let value = serde_json::to_value([
            status(QuestState::NotStarted, None),
            status(QuestState::Started, Some(QuestReward::Pending)),
            status(QuestState::Done, Some(QuestReward::Imbue)),
            status(QuestState::Done, Some(QuestReward::Socket)),
            status(QuestState::Done, Some(QuestReward::Scroll)),
            status(QuestState::Done, Some(QuestReward::Personalize)),
        ])
        .unwrap();
        assert_eq!(
            value,
            serde_json::json!([
                { "state": "notStarted", "reward": null },
                { "state": "started", "reward": "pending" },
                { "state": "done", "reward": "imbue" },
                { "state": "done", "reward": "socket" },
                { "state": "done", "reward": "scroll" },
                { "state": "done", "reward": "personalize" },
            ])
        );
    }
}
