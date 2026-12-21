//! What a restore of a backup of the collection, or an import of the data, does with the dated
//! collection and the trophies of a game mode that it brings:
//!
//! - the trophies brought are added to those of the mode, one per start date: a trophy of the
//!   mode is never overwritten nor lost ([`merged_trophies`]);
//! - the dated collection brought is put back, unless a trophy has its start date or another
//!   one is in progress: the user then chooses which one is kept ([`decide`]).

use d2r_core::game_mode::GameMode;
use serde::Deserialize;

use crate::collection::dated_collection::DatedCollection;
use crate::collection::dated_store::LoadedDatedCollection;
use crate::collection::trophy::Trophy;
use crate::models::collection::DatedOutcome;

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

/// What becomes of the dated collection `brought` (none when nothing is brought) while the mode
/// holds `current` and the trophies `trophies` (those brought included), as the user chose
/// (`choice`, ignored without a conflict):
///
/// | Case | Outcome |
/// |---|---|
/// | nothing brought | `None`: the one in progress stays |
/// | a trophy has its start date | `AlreadyTrophy`: not put back |
/// | none in progress | `Restored` |
/// | one in progress of the same start date | `Replaced`: set aside first |
/// | another one in progress, readable or not | the choice: `Kept` or `Replaced` |
pub fn decide(
    brought: Option<&DatedCollection>,
    current: &LoadedDatedCollection,
    trophies: &[Trophy],
    choice: Option<DatedChoice>,
) -> Result<DatedOutcome, ChoiceRequired> {
    let Some(brought) = brought else {
        return Ok(DatedOutcome::None);
    };
    let started_at = brought.started_at();
    if trophies
        .iter()
        .any(|trophy| trophy.started_at() == started_at)
    {
        return Ok(DatedOutcome::AlreadyTrophy);
    }
    match current {
        LoadedDatedCollection::Absent => Ok(DatedOutcome::Restored),
        LoadedDatedCollection::Kept(current) if current.started_at() == started_at => {
            Ok(DatedOutcome::Replaced)
        }
        LoadedDatedCollection::Kept(_) | LoadedDatedCollection::Unreadable { .. } => match choice {
            None => Err(ChoiceRequired),
            Some(DatedChoice::Keep) => Ok(DatedOutcome::Kept),
            Some(DatedChoice::Replace) => Ok(DatedOutcome::Replaced),
        },
    }
}

/// Logs what became of the dated collection of `mode` that `from` brought (`the backup
/// 20261208-ROTW`, `the import`), the one in progress set aside in `set_aside` when it was
/// replaced. Nothing is logged when nothing was brought or when it cannot be read: its read
/// logs it.
pub fn log_dated_outcome(
    mode: GameMode,
    from: &str,
    outcome: DatedOutcome,
    set_aside: Option<&str>,
) {
    match outcome {
        DatedOutcome::None | DatedOutcome::Unreadable => {}
        DatedOutcome::Restored => {
            tracing::info!("Dated collection of {mode} put back from {from}");
        }
        DatedOutcome::Replaced => {
            let set_aside = set_aside.map_or_else(
                || "nothing set aside".to_owned(),
                |path| format!("the one in progress set aside in {path}"),
            );
            tracing::info!("Dated collection of {mode} replaced by the one of {from}; {set_aside}");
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

    use d2r_core::game_mode::{GameKind, GameMode};
    use tracing::Level;

    use super::{ChoiceRequired, DatedChoice, decide, log_dated_outcome, merged_trophies};
    use crate::collection::dated_collection::DatedCollection;
    use crate::collection::dated_store::LoadedDatedCollection;
    use crate::collection::rune_counts::RuneCounts;
    use crate::collection::start_snapshot::StartSnapshot;
    use crate::collection::trophy::Trophy;
    use crate::models::collection::DatedOutcome;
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

    const CHOICES: [Option<DatedChoice>; 3] =
        [None, Some(DatedChoice::Keep), Some(DatedChoice::Replace)];

    #[test]
    fn nothing_brought_keeps_the_dated_collection_in_progress_whatever_the_choice() {
        for current in [LoadedDatedCollection::Absent, in_progress(1), unreadable()] {
            for choice in CHOICES {
                assert_eq!(decide(None, &current, &[], choice), Ok(DatedOutcome::None));
            }
        }
    }

    #[test]
    fn a_dated_collection_brought_is_put_back_when_none_is_in_progress() {
        for choice in CHOICES {
            assert_eq!(
                decide(
                    Some(&dated(5)),
                    &LoadedDatedCollection::Absent,
                    &[trophy(1, 2)],
                    choice
                ),
                Ok(DatedOutcome::Restored)
            );
        }
    }

    #[test]
    fn a_dated_collection_whose_start_date_is_that_of_a_trophy_is_not_put_back() {
        for current in [LoadedDatedCollection::Absent, in_progress(1), unreadable()] {
            for choice in CHOICES {
                assert_eq!(
                    decide(
                        Some(&dated(5)),
                        &current,
                        &[trophy(1, 2), trophy(5, 9)],
                        choice
                    ),
                    Ok(DatedOutcome::AlreadyTrophy)
                );
            }
        }
    }

    #[test]
    fn the_same_dated_collection_in_progress_is_replaced_without_a_choice() {
        for choice in CHOICES {
            assert_eq!(
                decide(Some(&dated(5)), &in_progress(5), &[], choice),
                Ok(DatedOutcome::Replaced)
            );
        }
    }

    #[test]
    fn another_dated_collection_in_progress_readable_or_not_needs_the_choice_of_the_user() {
        for current in [in_progress(1), unreadable()] {
            let decided = |choice| decide(Some(&dated(5)), &current, &[], choice);
            assert_eq!(decided(None), Err(ChoiceRequired));
            assert_eq!(decided(Some(DatedChoice::Keep)), Ok(DatedOutcome::Kept));
            assert_eq!(
                decided(Some(DatedChoice::Replace)),
                Ok(DatedOutcome::Replaced)
            );
        }
    }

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

    #[test]
    fn what_became_of_the_dated_collection_brought_is_logged() {
        let mode = GameMode::new(GameKind::Warlock, false);
        let logged = |outcome, set_aside| {
            captured(|| log_dated_outcome(mode, "the backup 20261208-ROTW", outcome, set_aside)).1
        };
        let info = |text: &str| vec![(Level::INFO, text.to_owned())];
        assert_eq!(logged(DatedOutcome::None, None), []);
        assert_eq!(logged(DatedOutcome::Unreadable, None), []);
        assert_eq!(
            logged(DatedOutcome::Restored, None),
            info(
                "Dated collection of Reign of the Warlock, softcore put back from the backup \
                 20261208-ROTW"
            )
        );
        assert_eq!(
            logged(DatedOutcome::Replaced, Some("C:\\set-aside\\dated.json")),
            info(
                "Dated collection of Reign of the Warlock, softcore replaced by the one of the \
                 backup 20261208-ROTW; the one in progress set aside in C:\\set-aside\\dated.json"
            )
        );
        assert_eq!(
            logged(DatedOutcome::Replaced, None),
            info(
                "Dated collection of Reign of the Warlock, softcore replaced by the one of the \
                 backup 20261208-ROTW; nothing set aside"
            )
        );
        assert_eq!(
            logged(DatedOutcome::Kept, None),
            info(
                "Dated collection of Reign of the Warlock, softcore in progress kept, as the \
                 user chose: the one of the backup 20261208-ROTW is not put back"
            )
        );
        assert_eq!(
            logged(DatedOutcome::AlreadyTrophy, None),
            info(
                "Dated collection of the backup 20261208-ROTW not put back for Reign of the \
                 Warlock, softcore: a trophy has its start date"
            )
        );
    }

    #[test]
    fn a_choice_is_read_from_its_name() {
        let read = |name: &str| serde_json::from_str::<DatedChoice>(&format!("\"{name}\""));
        assert_eq!(read("keep").ok(), Some(DatedChoice::Keep));
        assert_eq!(read("replace").ok(), Some(DatedChoice::Replace));
        assert!(read("Keep").is_err());
    }
}
