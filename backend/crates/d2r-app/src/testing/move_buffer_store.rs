//! Hand-written move buffer store for the tests: the references of each game mode held in
//! memory, unreadable or unwritable on demand, with the number of writes.

use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};

use d2r_core::game_mode::GameMode;
use d2r_core::move_buffer::ItemReference;

use crate::item_move::buffer_store::MoveBufferStore;

/// What the fake store holds.
#[derive(Default)]
struct State {
    references: HashMap<GameMode, Vec<ItemReference>>,
    unreadable: Option<String>,
    unwritable: bool,
    writes: usize,
}

/// References in memory, one buffer per game mode; its clones share them.
#[derive(Clone, Default)]
pub struct FakeMoveBufferStore(Arc<Mutex<State>>);

impl FakeMoveBufferStore {
    /// A store holding `references` as the buffer of the default mode (Reign of the Warlock,
    /// softcore).
    pub fn with_references(self, references: Vec<ItemReference>) -> Self {
        self.with_references_of(GameMode::default(), references)
    }

    /// A store holding `references` as the buffer of `mode`.
    pub fn with_references_of(self, mode: GameMode, references: Vec<ItemReference>) -> Self {
        self.state().references.insert(mode, references);
        self
    }

    /// A store whose files cannot be read, for `reason`.
    pub fn unreadable(self, reason: &str) -> Self {
        self.state().unreadable = Some(reason.to_owned());
        self
    }

    /// A store whose files cannot be written.
    pub fn unwritable(self) -> Self {
        self.state().unwritable = true;
        self
    }

    /// The references of the buffer of the default mode last written (or given), none before.
    pub fn references(&self) -> Option<Vec<ItemReference>> {
        self.references_of(GameMode::default())
    }

    /// The references of the buffer of `mode` last written (or given), none before.
    pub fn references_of(&self, mode: GameMode) -> Option<Vec<ItemReference>> {
        self.state().references.get(&mode).cloned()
    }

    /// Number of successful writes, every mode together.
    pub fn writes(&self) -> usize {
        self.state().writes
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().expect("move buffer store")
    }
}

impl MoveBufferStore for FakeMoveBufferStore {
    fn load(&self, mode: GameMode) -> Result<Option<Vec<ItemReference>>, String> {
        let state = self.state();
        match &state.unreadable {
            Some(reason) => Err(reason.clone()),
            None => Ok(state.references.get(&mode).cloned()),
        }
    }

    fn save(&self, mode: GameMode, references: &[ItemReference]) -> io::Result<()> {
        let mut state = self.state();
        if state.unwritable {
            return Err(io::Error::other("disk full"));
        }
        state.references.insert(mode, references.to_vec());
        state.writes += 1;
        Ok(())
    }
}
