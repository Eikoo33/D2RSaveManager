//! What a restore of a backup of the collection, or an import of the data, does with the dated
//! collection and the trophies of a game mode that it brings:
//!
//! - the trophies brought are added to those of the mode, one per start date: a trophy of the
//!   mode is never overwritten nor lost ([`merged_trophies`]);
//! - the dated collection in progress is ended when a trophy brought has its start date: it
//!   was already won elsewhere, so it is set aside and removed ([`decide`]);
//! - the dated collection brought is put back, unless a trophy has its start date or another
//!   one is in progress: the user then chooses which one is kept ([`decide`]).

use d2r_core::game_mode::GameMode;
use serde::Deserialize;

use crate::collection::collection_dto::DatedOutcome;
use crate::collection::dated_store::LoadedDatedCollection;
use crate::collection::trophy::Trophy;
use crate::time::timestamp::Timestamp;

/// What the user chose when a backup or a zip brings another dated collection than the one in
/// progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatedChoice {
    /// The dated collection in progress is kept.
    Keep,
    /// The dated collection brought replaces it, once it is set aside.
    Replace,
}

/// The dated collection brought is not the one in progress, and the user did not choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChoiceRequired;

/// What a restore or an import does with the dated collection of a mode: what becomes of the
/// one it brings, and whether the one in progress was already won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatedDecision {
    /// What becomes of the dated collection brought.
    pub outcome: DatedOutcome,
    /// A trophy brought has the start date of the dated collection in progress: it was already
    /// won elsewhere. It is set aside, then removed unless the one brought is written in its
    /// place.
    pub won_as_trophy: bool,
}

impl DatedDecision {
    /// Whether the dated collection in progress is set aside first.
    pub fn sets_aside(self) -> bool {
        self.won_as_trophy || self.outcome == DatedOutcome::Replaced
    }

    /// Whether the dated collection brought is written.
    pub fn puts_back(self) -> bool {
        matches!(
            self.outcome,
            DatedOutcome::Restored | DatedOutcome::Replaced
        )
    }

    /// Whether the dated collection in progress is removed, nothing being written in its place.
    pub fn removes(self) -> bool {
        self.won_as_trophy && !self.puts_back()
    }
}

/// What becomes of the dated collection `brought` (absent when nothing is brought) while the
/// mode holds `current` and the trophies `trophies` (those brought included), `brought_trophies`
/// being those brought, as the user chose (`choice`, ignored without a conflict).
///
/// The one in progress is won as a trophy (`won_as_trophy`) when one of `brought_trophies` has
/// its start date; one that cannot be read never is. Then:
///
/// | Brought | In progress | Outcome |
/// |---|---|---|
/// | nothing | any | `None` |
/// | unreadable | any | `Unreadable` |
/// | a trophy has its start date | any | `AlreadyTrophy` |
/// | other | none, or won as a trophy | `Restored` |
/// | other | not won, same start date | `Replaced`: set aside first |
/// | other | not won, another start date, readable or not | the choice: `Kept` or `Replaced` |
pub fn decide(
    brought: &LoadedDatedCollection,
    current: &LoadedDatedCollection,
    trophies: &[Trophy],
    brought_trophies: &[Trophy],
    choice: Option<DatedChoice>,
) -> Result<DatedDecision, ChoiceRequired> {
    let won_as_trophy = match current {
        LoadedDatedCollection::Kept(current) => {
            has_trophy_of(brought_trophies, current.started_at())
        }
        LoadedDatedCollection::Absent | LoadedDatedCollection::Unreadable { .. } => false,
    };
    let outcome = match brought {
        LoadedDatedCollection::Absent => DatedOutcome::None,
        LoadedDatedCollection::Unreadable { .. } => DatedOutcome::Unreadable,
        LoadedDatedCollection::Kept(brought) => {
            let started_at = brought.started_at();
            if has_trophy_of(trophies, started_at) {
                DatedOutcome::AlreadyTrophy
            } else if won_as_trophy {
                DatedOutcome::Restored
            } else {
                match current {
                    LoadedDatedCollection::Absent => DatedOutcome::Restored,
                    LoadedDatedCollection::Kept(current) if current.started_at() == started_at => {
                        DatedOutcome::Replaced
                    }
                    LoadedDatedCollection::Kept(_) | LoadedDatedCollection::Unreadable { .. } => {
                        match choice {
                            None => return Err(ChoiceRequired),
                            Some(DatedChoice::Keep) => DatedOutcome::Kept,
                            Some(DatedChoice::Replace) => DatedOutcome::Replaced,
                        }
                    }
                }
            }
        }
    };
    Ok(DatedDecision {
        outcome,
        won_as_trophy,
    })
}

/// Whether one of `trophies` started at `started_at`.
pub(crate) fn has_trophy_of(trophies: &[Trophy], started_at: Timestamp) -> bool {
    trophies
        .iter()
        .any(|trophy| trophy.started_at() == started_at)
}

/// Logs what became of the dated collection of `mode` that `from` brought (`the backup
/// 20261208-ROTW`, `the import`) as `decision` says, the one in progress set aside in
/// `set_aside`: first the end of the one in progress when it was won as a trophy, then what
/// became of the one brought. Nothing is logged of the one brought when nothing was brought or
/// when it cannot be read: its read logs it.
pub fn log_dated_outcome(
    mode: GameMode,
    from: &str,
    decision: DatedDecision,
    set_aside: Option<&str>,
) {
    let set_aside = || {
        set_aside.map_or_else(
            || "nothing set aside".to_owned(),
            |path| format!("the one in progress set aside in {path}"),
        )
    };
    if decision.won_as_trophy {
        tracing::info!(
            "Dated collection of {mode} in progress ended: a trophy of {from} has its start \
             date; {}",
            set_aside()
        );
    }
    match decision.outcome {
        DatedOutcome::None | DatedOutcome::Unreadable => {}
        DatedOutcome::Restored => {
            tracing::info!("Dated collection of {mode} put back from {from}");
        }
        DatedOutcome::Replaced => {
            tracing::info!(
                "Dated collection of {mode} replaced by the one of {from}; {}",
                set_aside()
            );
        }
        DatedOutcome::Kept => {
            tracing::info!(
                "Dated collection of {mode} in progress kept, as the user chose: the one of \
                 {from} is not put back"
            );
        }
        DatedOutcome::AlreadyTrophy => {
            tracing::info!(
                "Dated collection of {from} not put back for {mode}: a trophy has its start date"
            );
        }
    }
}

/// The trophies `kept` by the mode, with those of `brought` added, sorted by start date: a
/// trophy of `brought` whose start date is that of a trophy kept is not added, so that none is
/// doubled and none kept is lost.
pub fn merged_trophies(mut kept: Vec<Trophy>, brought: &[Trophy]) -> Vec<Trophy> {
    for trophy in brought {
        if !kept
            .iter()
            .any(|held| held.started_at() == trophy.started_at())
        {
            kept.push(trophy.clone());
        }
    }
    kept.sort_by_key(Trophy::started_at);
    kept
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use d2r_core::game_mode::GameMode;
    use d2r_game_data::game_kind::GameKind;
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        ChoiceRequired, DatedChoice, DatedDecision, decide, log_dated_outcome, merged_trophies,
    };
    use crate::collection::collection_dto::DatedOutcome;
    use crate::collection::dated_collection::DatedCollection;
    use crate::collection::dated_store::LoadedDatedCollection;
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::testing::log_capture::captured;
    use crate::time::timestamp::Timestamp;

    fn dated(millis: i64) -> DatedCollection {
        DatedCollection::start(
            Timestamp::from_millis(millis),
            StartSnapshot::new([], RuneCounts::default()),
        )
    }

    fn trophy(millis: i64, ended: i64) -> Trophy {
        Trophy::restore(
            Timestamp::from_millis(millis),
            Timestamp::from_millis(ended),
            BTreeMap::new(),
        )
    }

    fn in_progress(millis: i64) -> LoadedDatedCollection {
        LoadedDatedCollection::Kept(dated(millis))
    }

    fn unreadable() -> LoadedDatedCollection {
        LoadedDatedCollection::Unreadable {
            reason: "bad json".to_owned(),
        }
    }

    const NOTHING: LoadedDatedCollection = LoadedDatedCollection::Absent;

    const CHOICES: [Option<DatedChoice>; 3] =
        [None, Some(DatedChoice::Keep), Some(DatedChoice::Replace)];

    /// The decision `outcome`, the one in progress not won.
    fn only(outcome: DatedOutcome) -> Result<DatedDecision, ChoiceRequired> {
        Ok(DatedDecision {
            outcome,
            won_as_trophy: false,
        })
    }

    /// The decision `outcome`, the one in progress won as a trophy.
    fn won(outcome: DatedOutcome) -> Result<DatedDecision, ChoiceRequired> {
        Ok(DatedDecision {
            outcome,
            won_as_trophy: true,
        })
    }

    #[tag(unit)]
    #[test]
    fn nothing_brought_keeps_the_dated_collection_in_progress_whatever_the_choice() {
        for current in [NOTHING, in_progress(1), unreadable()] {
            for choice in CHOICES {
                assert_eq!(
                    decide(&NOTHING, &current, &[], &[], choice),
                    only(DatedOutcome::None)
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_brought_that_cannot_be_read_leaves_the_one_in_progress_alone() {
        for current in [NOTHING, in_progress(1), unreadable()] {
            for choice in CHOICES {
                assert_eq!(
                    decide(&unreadable(), &current, &[trophy(3, 4)], &[], choice),
                    only(DatedOutcome::Unreadable)
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_brought_is_put_back_when_none_is_in_progress() {
        for choice in CHOICES {
            assert_eq!(
                decide(&in_progress(5), &NOTHING, &[trophy(1, 2)], &[], choice),
                only(DatedOutcome::Restored)
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_dated_collection_whose_start_date_is_that_of_a_trophy_is_not_put_back() {
        for current in [NOTHING, in_progress(1), unreadable()] {
            for choice in CHOICES {
                assert_eq!(
                    decide(
                        &in_progress(5),
                        &current,
                        &[trophy(1, 2), trophy(5, 9)],
                        &[],
                        choice
                    ),
                    only(DatedOutcome::AlreadyTrophy)
                );
            }
        }
    }

    #[tag(unit)]
    #[test]
    fn the_same_dated_collection_in_progress_is_replaced_without_a_choice() {
        for choice in CHOICES {
            assert_eq!(
                decide(&in_progress(5), &in_progress(5), &[], &[], choice),
                only(DatedOutcome::Replaced)
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn another_dated_collection_in_progress_readable_or_not_needs_the_choice_of_the_user() {
        for current in [in_progress(1), unreadable()] {
            let decided = |choice| decide(&in_progress(5), &current, &[], &[], choice);
            assert_eq!(decided(None), Err(ChoiceRequired));
            assert_eq!(decided(Some(DatedChoice::Keep)), only(DatedOutcome::Kept));
            assert_eq!(
                decided(Some(DatedChoice::Replace)),
                only(DatedOutcome::Replaced)
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_trophy_brought_with_the_start_date_of_the_one_in_progress_ends_it_without_a_choice() {
        // the one in progress started at 5; a trophy brought started at 5 too
        let brought_trophies = [trophy(5, 9), trophy(7, 8)];
        let trophies = [trophy(1, 2), trophy(5, 9), trophy(7, 8)];
        for choice in CHOICES {
            let decided = |brought: &LoadedDatedCollection| {
                decide(
                    brought,
                    &in_progress(5),
                    &trophies,
                    &brought_trophies,
                    choice,
                )
            };
            // nothing brought, or a dated collection that cannot be read
            assert_eq!(decided(&NOTHING), won(DatedOutcome::None));
            assert_eq!(decided(&unreadable()), won(DatedOutcome::Unreadable));
            // the same one brought, or another one that a trophy holds: none is put back
            assert_eq!(decided(&in_progress(5)), won(DatedOutcome::AlreadyTrophy));
            assert_eq!(decided(&in_progress(7)), won(DatedOutcome::AlreadyTrophy));
            // another one brought is put back as if none was in progress
            assert_eq!(decided(&in_progress(8)), won(DatedOutcome::Restored));
        }
    }

    #[tag(unit)]
    #[test]
    fn only_a_trophy_brought_ends_the_dated_collection_in_progress() {
        // a trophy of the mode already has its start date: nothing brought has
        assert_eq!(
            decide(
                &NOTHING,
                &in_progress(5),
                &[trophy(5, 9)],
                &[trophy(1, 2)],
                None
            ),
            only(DatedOutcome::None)
        );
        // one that cannot be read has no start date: it is never ended
        assert_eq!(
            decide(
                &NOTHING,
                &unreadable(),
                &[trophy(5, 9)],
                &[trophy(5, 9)],
                None
            ),
            only(DatedOutcome::None)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_decision_says_what_is_set_aside_written_and_removed() {
        use DatedOutcome::{AlreadyTrophy, Kept, None, Replaced, Restored, Unreadable};
        // (outcome, won as a trophy) -> (set aside, put back, removed)
        let cases = [
            ((None, false), (false, false, false)),
            ((Unreadable, false), (false, false, false)),
            ((AlreadyTrophy, false), (false, false, false)),
            ((Kept, false), (false, false, false)),
            ((Restored, false), (false, true, false)),
            ((Replaced, false), (true, true, false)),
            ((None, true), (true, false, true)),
            ((Unreadable, true), (true, false, true)),
            ((AlreadyTrophy, true), (true, false, true)),
            ((Restored, true), (true, true, false)),
        ];
        for ((outcome, won_as_trophy), expected) in cases {
            let decision = DatedDecision {
                outcome,
                won_as_trophy,
            };
            assert_eq!(
                (
                    decision.sets_aside(),
                    decision.puts_back(),
                    decision.removes()
                ),
                expected,
                "{decision:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn the_trophies_brought_are_added_once_each_and_none_kept_is_lost() {
        let kept = vec![trophy(0, 1), trophy(5, 6)];
        // the trophy started at 0 is one kept, with another end
        let brought = [trophy(9, 10), trophy(0, 3)];
        assert_eq!(
            merged_trophies(kept, &brought),
            [trophy(0, 1), trophy(5, 6), trophy(9, 10)]
        );
    }

    #[tag(unit)]
    #[test]
    fn what_became_of_the_dated_collections_is_logged() {
        let mode = GameMode::new(GameKind::Warlock, false);
        let logged = |outcome, won_as_trophy, set_aside| {
            let decision = DatedDecision {
                outcome,
                won_as_trophy,
            };
            captured(|| log_dated_outcome(mode, "the backup 20261208-ROTW", decision, set_aside)).1
        };
        let info = |text: &str| (Level::INFO, text.to_owned());
        assert_eq!(logged(DatedOutcome::None, false, None), []);
        assert_eq!(logged(DatedOutcome::Unreadable, false, None), []);
        assert_eq!(
            logged(DatedOutcome::Restored, false, None),
            [info(
                "Dated collection of Reign of the Warlock, softcore put back from the backup \
                 20261208-ROTW"
            )]
        );
        assert_eq!(
            logged(
                DatedOutcome::Replaced,
                false,
                Some("C:\\set-aside\\dated.json")
            ),
            [info(
                "Dated collection of Reign of the Warlock, softcore replaced by the one of the \
                 backup 20261208-ROTW; the one in progress set aside in C:\\set-aside\\dated.json"
            )]
        );
        assert_eq!(
            logged(DatedOutcome::Replaced, false, None),
            [info(
                "Dated collection of Reign of the Warlock, softcore replaced by the one of the \
                 backup 20261208-ROTW; nothing set aside"
            )]
        );
        assert_eq!(
            logged(DatedOutcome::Kept, false, None),
            [info(
                "Dated collection of Reign of the Warlock, softcore in progress kept, as the \
                 user chose: the one of the backup 20261208-ROTW is not put back"
            )]
        );
        assert_eq!(
            logged(DatedOutcome::AlreadyTrophy, false, None),
            [info(
                "Dated collection of the backup 20261208-ROTW not put back for Reign of the \
                 Warlock, softcore: a trophy has its start date"
            )]
        );
        let ended = |set_aside: &str| {
            info(&format!(
                "Dated collection of Reign of the Warlock, softcore in progress ended: a trophy \
                 of the backup 20261208-ROTW has its start date; {set_aside}"
            ))
        };
        assert_eq!(
            logged(DatedOutcome::None, true, Some("C:\\set-aside\\dated.json")),
            [ended(
                "the one in progress set aside in C:\\set-aside\\dated.json"
            )]
        );
        assert_eq!(
            logged(DatedOutcome::Restored, true, None),
            [
                ended("nothing set aside"),
                info(
                    "Dated collection of Reign of the Warlock, softcore put back from the backup \
                     20261208-ROTW"
                )
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn a_choice_is_read_from_its_name() {
        let read = |name: &str| serde_json::from_str::<DatedChoice>(&format!("\"{name}\""));
        assert_eq!(read("keep").ok(), Some(DatedChoice::Keep));
        assert_eq!(read("replace").ok(), Some(DatedChoice::Replace));
        assert!(read("Keep").is_err());
    }
}
