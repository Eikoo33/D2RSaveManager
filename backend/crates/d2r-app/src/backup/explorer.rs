//! The folders of the backups opened in the file explorer of Windows, through the
//! `FolderOpener` port: the folder of the copies, or one of its dated backups. A folder is
//! only opened once found, never created.

use std::path::PathBuf;

use crate::backup::restore_error::RestoreError;
use crate::folder_opener::FolderOpener;

/// Opens `folder` in the file explorer once found, and logs it; a folder refused is logged
/// (`INFO`: refused by a rule) and not opened.
pub fn open_in_explorer(
    opener: &dyn FolderOpener,
    folder: Result<PathBuf, RestoreError>,
) -> Result<(), RestoreError> {
    match folder {
        Ok(folder) => {
            tracing::info!("Backup folder opened in the Explorer: {}", folder.display());
            opener.open(&folder);
            Ok(())
        }
        Err(refusal) => {
            tracing::info!("Backup folder not opened in the Explorer: {refusal}");
            Err(refusal)
        }
    }
}
