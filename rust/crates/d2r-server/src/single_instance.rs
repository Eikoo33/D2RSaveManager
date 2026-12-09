//! A single backend per data folder: the first one holds a lock on a file of the folder for
//! as long as it runs (the system releases it when the process ends, even abruptly).

use std::fs::{self, File};
use std::io::{self, ErrorKind};
use std::path::Path;

/// Name of the lock file, in the data folder.
const LOCK_FILE: &str = "d2r-save-manager.lock";

/// The lock of the data folder, held until dropped.
#[derive(Debug)]
pub struct InstanceLock {
    _file: File,
}

/// The lock of `data_dir` (created if missing), or none if another backend already holds it.
pub fn lock(data_dir: &Path) -> io::Result<Option<InstanceLock>> {
    fs::create_dir_all(data_dir)?;
    let file = File::options()
        .create(true)
        .write(true)
        .truncate(false)
        .open(data_dir.join(LOCK_FILE))?;
    match file.try_lock() {
        Ok(()) => Ok(Some(InstanceLock { _file: file })),
        Err(error) => {
            let error = io::Error::from(error);
            // held elsewhere: the only refusal that is not a failure
            (error.kind() == ErrorKind::WouldBlock)
                .then_some(None)
                .ok_or(error)
        }
    }
}

/// The address of the interface of a backend listening on `address` and `port`; listening on
/// every address, it is reached on the loopback.
pub fn interface_url(address: &str, port: u16) -> String {
    let address = match address {
        "0.0.0.0" => "127.0.0.1",
        "::" => "::1",
        other => other,
    };
    if address.contains(':') {
        format!("http://[{address}]:{port}/")
    } else {
        format!("http://{address}:{port}/")
    }
}

#[cfg(test)]
mod tests {
    use super::{interface_url, lock};
    use crate::temp_dir::TempDir;

    #[test]
    fn the_lock_of_a_data_folder_is_refused_while_held_and_given_once_released() {
        let dir = TempDir::new();
        let held = lock(dir.path()).unwrap();
        assert!(held.is_some());

        assert!(lock(dir.path()).unwrap().is_none());

        drop(held);
        assert!(lock(dir.path()).unwrap().is_some());
    }

    #[test]
    fn a_missing_data_folder_is_created_to_be_locked() {
        let dir = TempDir::new();
        let data_dir = dir.path().join("new").join("data");

        assert!(lock(&data_dir).unwrap().is_some());
    }

    #[test]
    fn the_interface_is_at_the_address_and_port_listened_on() {
        assert_eq!(interface_url("127.0.0.1", 8080), "http://127.0.0.1:8080/");
        assert_eq!(interface_url("localhost", 1), "http://localhost:1/");
        // an IPv6 address goes between brackets
        assert_eq!(interface_url("::1", 18191), "http://[::1]:18191/");
    }

    #[test]
    fn a_backend_listening_on_every_address_is_opened_on_the_loopback() {
        assert_eq!(interface_url("0.0.0.0", 8080), "http://127.0.0.1:8080/");
        assert_eq!(interface_url("::", 18191), "http://[::1]:18191/");
    }
}
