//! Port to the file of the move buffer (`move-buffer.json` of the data folder); the adapter
//! lives in `d2r-infra`.

use std::io;

use d2r_core::move_buffer::ItemReference;

/// Reading and writing of the references of the move buffer, whole.
pub trait MoveBufferStore {
    /// The references kept, in the order they were added; none if the file is absent, why it
    /// cannot be read otherwise (for the logs).
    fn load(&self) -> Result<Option<Vec<ItemReference>>, String>;

    /// Writes `references`, replacing the file.
    fn save(&self, references: &[ItemReference]) -> io::Result<()>;
}
