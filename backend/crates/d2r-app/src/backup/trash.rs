//! The Recycle Bin of Windows (`Trash` port), where a backup deleted by the user goes; the
//! adapter lives in `d2r-infra`.

use std::path::Path;
use std::sync::Arc;

/// Sends files and folders to the Recycle Bin, where the user can still get them back.
pub trait Trash {
    /// Sends `path`, a file or a folder with everything it holds, to the Recycle Bin; the reason
    /// given by the system if it could not be, `path` then left where it is.
    fn send_to_trash(&self, path: &Path) -> Result<(), String>;
}

/// A Recycle Bin shared between several services takes what the Recycle Bin takes.
impl<T: Trash + ?Sized> Trash for Arc<T> {
    fn send_to_trash(&self, path: &Path) -> Result<(), String> {
        (**self).send_to_trash(path)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::Arc;

    use d2r_test_tag::tag;

    use super::Trash;
    use crate::testing::trash::FakeTrash;

    #[tag(unit)]
    #[test]
    fn a_shared_recycle_bin_takes_what_the_recycle_bin_takes() {
        let trash = Arc::new(FakeTrash::default().refusing(r"C:\copies\20261209-ROTW"));
        let shared: Arc<dyn Trash> = trash.clone();
        assert_eq!(
            shared.send_to_trash(Path::new(r"C:\copies\20261210-ROTW")),
            Ok(())
        );
        assert_eq!(
            shared.send_to_trash(Path::new(r"C:\copies\20261209-ROTW")),
            Err("access denied".to_owned())
        );
        assert_eq!(trash.trashed(), [Path::new(r"C:\copies\20261210-ROTW")]);
    }
}
