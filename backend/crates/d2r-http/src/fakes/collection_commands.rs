//! The collections of the fake application: the commands received, the refusal and the
//! answers set by the tests.

use std::sync::Mutex;

use d2r_app::collection::collection_service::{CollectionError, CollectionStart, StartChoice};
use d2r_app::inbound::CollectionCommands;
use d2r_app::models::collection::{CollectionState, CollectionView, OriginLabels};
use d2r_core::game_mode::GameMode;

use super::FakeApp;

/// A command of the collections received by the fake application.
#[derive(Debug, PartialEq)]
pub(crate) enum CollectionCommand {
    View,
    Start(StartChoice),
    MarkSeen,
    Novelties(GameMode),
}

/// The answers of the collections, and the commands they received.
pub(crate) struct FakeCollections {
    /// Refusal of the next start or of the next clearing of the novelties, none for a success.
    pub refusal: Mutex<Option<CollectionError>>,
    /// The collection answered, made anew at each read.
    pub view: fn() -> CollectionView,
    /// What a start answers.
    pub start: CollectionStart,
    /// The novelties cleared by the next clearing.
    pub seen: usize,
    /// The novelties of each mode, none for the others.
    pub novelties: Vec<(GameMode, usize)>,
    /// Each command received.
    pub received: Mutex<Vec<CollectionCommand>>,
}

impl Default for FakeCollections {
    /// The collection of the default mode not started, no novelty.
    fn default() -> Self {
        FakeCollections {
            refusal: Mutex::default(),
            view: not_started,
            start: CollectionStart {
                from_chronicle: 0,
                found_before: 0,
            },
            seen: 0,
            novelties: Vec::new(),
            received: Mutex::default(),
        }
    }
}

/// The collection of the default mode, not started, without its categories.
pub(crate) fn not_started() -> CollectionView {
    CollectionView {
        game_mode: GameMode::default(),
        state: CollectionState::NotStarted,
        started_at: None,
        found: 0,
        total: 0,
        novelties: 0,
        origin_labels: OriginLabels {
            chronicle: "Chronicle",
            scan: "Scan",
            found_before: "Found before",
        },
        categories: Vec::new(),
        last_finds: Vec::new(),
        progress: Vec::new(),
    }
}

impl FakeCollections {
    /// Records `command`, then answers `answer` unless a refusal was set.
    fn command<T>(&self, command: CollectionCommand, answer: T) -> Result<T, CollectionError> {
        self.received.lock().unwrap().push(command);
        self.refusal.lock().unwrap().take().map_or(Ok(answer), Err)
    }
}

impl CollectionCommands for FakeApp {
    fn collection(&self) -> CollectionView {
        let collections = &self.collections;
        collections
            .received
            .lock()
            .unwrap()
            .push(CollectionCommand::View);
        (collections.view)()
    }

    fn start_collection(&self, choice: StartChoice) -> Result<CollectionStart, CollectionError> {
        let collections = &self.collections;
        collections.command(CollectionCommand::Start(choice), collections.start)
    }

    fn mark_collection_seen(&self) -> Result<usize, CollectionError> {
        let collections = &self.collections;
        collections.command(CollectionCommand::MarkSeen, collections.seen)
    }

    fn collection_novelties(&self, mode: GameMode) -> usize {
        let collections = &self.collections;
        collections
            .received
            .lock()
            .unwrap()
            .push(CollectionCommand::Novelties(mode));
        collections
            .novelties
            .iter()
            .find(|(of, _)| *of == mode)
            .map_or(0, |(_, novelties)| *novelties)
    }
}
