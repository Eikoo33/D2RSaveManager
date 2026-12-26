//! Detection of the game among the processes of the system (`GameProbe` port), through the
//! `sysinfo` crate (Windows API, without `tasklist.exe`, which the former backend ran). The
//! backend runs on Windows only.

use d2r_app::game_process::GameProbe;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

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
    pub fn named(image: &str) -> Self {
        ProcessProbe {
            image: image.to_owned(),
        }
    }

    /// Whether the process of identifier `process` has the image looked for. Only this process
    /// is looked at.
    pub fn is_process(&self, process: u32) -> bool {
        self.is_among(ProcessesToUpdate::Some(&[Pid::from_u32(process)]))
    }

    /// Whether one of `processes` has the image looked for; not if they cannot be listed.
    fn is_among(&self, processes: ProcessesToUpdate<'_>) -> bool {
        System::new().is_ok_and(|mut system| {
            // the list of the processes only: neither memory, nor processor, nor command line
            system.refresh_processes_specifics(processes, true, ProcessRefreshKind::nothing());
            system.processes().values().any(|process| {
                process
                    .name()
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&self.image)
            })
        })
    }
}

impl GameProbe for ProcessProbe {
    /// Whether a process of the system has the image looked for.
    fn is_running(&self) -> bool {
        self.is_among(ProcessesToUpdate::All)
    }
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use d2r_app::game_process::GameProbe;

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
    fn a_process_is_recognised_by_its_image_among_those_that_run() {
        let exe = env::current_exe().expect("test executable");
        let image = exe.file_name().expect("image").to_string_lossy();
        let test = ProcessProbe::named(&image);
        assert!(test.is_process(process::id()));
        // the idle process of Windows, and one that does not exist: identifiers are multiples of 4
        assert!(!test.is_process(0));
        assert!(!test.is_process(u32::MAX));
        assert!(!ProcessProbe::d2r().is_process(process::id()));
    }

    #[test]
    fn an_absent_image_is_not_found() {
        assert!(!ProcessProbe::named("no-such-image-d2r.exe").is_running());
        assert_eq!(ProcessProbe::d2r().image, "D2R.exe");
    }
}
