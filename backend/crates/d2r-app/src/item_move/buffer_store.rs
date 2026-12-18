//! Port to the files of the move buffer (one buffer per game mode, in the data folder); the
//! adapter lives in `d2r-infra`.

use std::io;

use d2r_core::game_mode::GameMode;
use d2r_core::move_buffer::ItemReference;

/// Reading and writing of the references of the move buffer of a game mode, whole. The
/// buffers of the modes are independent: writing that of one mode leaves the others as they
/// are.
pub trait MoveBufferStore {
    /// The references kept in the buffer of `mode`, in the order they were added; none if it
    /// was never written, why it cannot be read otherwise (for the logs).
    fn load(&self, mode: GameMode) -> Result<Option<Vec<ItemReference>>, String>;

    /// Writes `references` as the buffer of `mode`, replacing it.
    fn save(&self, mode: GameMode, references: &[ItemReference]) -> io::Result<()>;
}
