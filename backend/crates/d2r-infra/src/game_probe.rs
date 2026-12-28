//! Detection of the game among the processes of the system (`GameProbe` port), through the
//! `sysinfo` crate (Windows API, without `tasklist.exe`, which the former backend ran). The
//! backend runs on Windows only.

use d2r_app::game_process::GameProbe;
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System};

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

    /// Those of `processes`, given by their identifiers, that have the image looked for. The
    /// other processes of the system are not looked at.
    pub fn among(&self, processes: &[u32]) -> Vec<u32> {
        let processes: Vec<Pid> = processes.iter().copied().map(Pid::from_u32).collect();
        self.found(ProcessesToUpdate::Some(&processes))
    }

    /// The identifiers of those of `processes` that have the image looked for; none if they
    /// cannot be listed.
    fn found(&self, processes: ProcessesToUpdate<'_>) -> Vec<u32> {
        let found = System::new().map(|mut system| {
            // the list of the processes only: neither memory, nor processor, nor command line
            system.refresh_processes_specifics(processes, true, ProcessRefreshKind::nothing());
            let has_image = |process: &&Process| {
                let name = process.name().to_string_lossy();
                name.eq_ignore_ascii_case(&self.image)
            };
            let found = system.processes().values().filter(has_image);
            found.map(|process| process.pid().as_u32()).collect()
        });
        found.unwrap_or_default()
    }
}

impl GameProbe for ProcessProbe {
    /// Whether a process of the system has the image looked for.
    fn is_running(&self) -> bool {
        !self.found(ProcessesToUpdate::All).is_empty()
    }
}

#[cfg(test)]
mod tests {
    use std::{env, process};

    use d2r_app::game_process::GameProbe;
    use d2r_test_tag::tag;

    use super::ProcessProbe;

    #[tag(unit)]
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

    #[tag(unit)]
    #[test]
    fn the_processes_that_have_the_image_are_found_among_those_given() {
        let exe = env::current_exe().expect("test executable");
        let image = exe.file_name().expect("image").to_string_lossy();
        let test = ProcessProbe::named(&image);
        let id = process::id();
        // the idle process of Windows has the identifier 0, and none has the last one
        assert_eq!(test.among(&[0, id, u32::MAX]), [id]);
        assert_eq!(test.among(&[0]), Vec::<u32>::new());
        assert_eq!(test.among(&[]), Vec::<u32>::new());
        assert_eq!(ProcessProbe::d2r().among(&[id]), Vec::<u32>::new());
    }

    #[tag(unit)]
    #[test]
    fn an_absent_image_is_not_found() {
        assert!(!ProcessProbe::named("no-such-image-d2r.exe").is_running());
        assert_eq!(ProcessProbe::d2r().image, "D2R.exe");
    }
}
