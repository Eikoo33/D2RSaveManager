//! Places shared by the backups and the domains that read them: a dated folder of the folder
//! of the copies ([`DatedFolder`]), and the folder of the data folder where the replaced files
//! are set aside ([`SET_ASIDE_DIR`]).

use std::path::PathBuf;

/// Folder of the data folder where a restore sets the replaced characters aside.
pub(crate) const SET_ASIDE_DIR: &str = "set-aside";

/// A dated folder of a game mode in the folder of the copies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DatedFolder {
    /// Its name, `YYYYMMDD-<suffix of the mode>`.
    pub day: String,
    /// Its date, `YYYY-MM-DD`.
    pub date: String,
    /// Its path.
    pub path: PathBuf,
}
