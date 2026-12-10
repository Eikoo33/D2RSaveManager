//! Detection of the game among the processes of the system (`GameProbe` port), through the
//! `sysinfo` crate (Windows API, without `tasklist`). Unlike the Java, which ran
//! `tasklist.exe` (also from WSL, through `/mnt/c/Windows/System32`), the backend runs on
//! Windows only.

use d2r_app::backup::game_process::GameProbe;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System};

/// Image of the game.
const D2R: &str = "D2R.exe";

/// Looks for a process by the name of its image, whatever its case.
#[derive(Clone, Debug)]
pub struct ProcessProbe {
    image: String,
}

impl ProcessProbe {
    /// Looks for `D2R.exe`.
    pub fn d2r() -> Self {
        Self::named(D2R)
    }

    /// Looks for the image `image`.
    fn named(image: &str) -> Self {
        ProcessProbe {
            image: image.to_owned(),
        }
    }
}

impl GameProbe for ProcessProbe {
    /// Whether a process of the system has the image looked for; not if the processes cannot
    /// be listed, like the Java when `tasklist` failed.
    fn is_running(&self) -> bool {
        System::new().is_ok_and(|mut system| {
            // the list of the processes only: neither memory, nor processor, nor command line
            system.refresh_processes_specifics(
                ProcessesToUpdate::All,
                true,
                ProcessRefreshKind::nothing(),
            );
            system.processes().values().any(|process| {
                process
                    .name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&self.image)
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use std::env;

    use d2r_app::backup::game_process::GameProbe;

    use super::ProcessProbe;

    #[test]
    fn the_process_of_the_test_is_found_by_its_image_whatever_its_case() {
        let exe = env::current_exe().expect("test executable");
        let image = exe
            .file_name()
            .expect("image")
            .to_string_lossy()
            .to_uppercase();
        assert!(ProcessProbe::named(&image).is_running(), "{image}");
    }

    #[test]
    fn an_absent_image_is_not_found() {
        assert!(!ProcessProbe::named("no-such-image-d2r.exe").is_running());
        assert_eq!(ProcessProbe::d2r().image, "D2R.exe");
    }
}
