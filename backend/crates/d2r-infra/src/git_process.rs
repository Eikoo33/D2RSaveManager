//! The git processes of the commit and push of the saves (`GitClient` port): the git of the
//! machine (`git` on the PATH, Git for Windows), or the one of `D2R_GIT`.

use std::io::{self, Read};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use d2r_app::backup::git_sync::{GitCall, GitCallError, GitClient, GitOutput};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// Bytes of the output kept; the rest is read and ignored.
const MAX_OUTPUT: u64 = 8000;
/// How long the end of the output is waited for once git has ended.
const OUTPUT_WAIT: Duration = Duration::from_secs(5);
/// Delay between two checks of the end of git.
const POLL: Duration = Duration::from_millis(10);
/// `CREATE_NO_WINDOW`: git gets a console of its own, without window, which its children
/// share; the Ctrl+C and the closing of the console of the backend do not reach them, so a
/// clean stop lets them end.
const OWN_HIDDEN_CONSOLE: u32 = 0x0800_0000;

/// Runs a git executable.
#[derive(Clone, Debug)]
pub struct ProcessGit {
    program: PathBuf,
    env: Vec<(String, String)>,
    output_wait: Duration,
}

impl ProcessGit {
    /// Runs `program`, or `git` (found in the `PATH`) if it is blank.
    pub fn new(program: &str) -> Self {
        let program = program.trim();
        ProcessGit {
            program: PathBuf::from(if program.is_empty() { "git" } else { program }),
            env: Vec::new(),
            output_wait: OUTPUT_WAIT,
        }
    }

    /// The same git, with the environment variables `env` in addition.
    #[cfg(test)]
    fn with_env(self, env: Vec<(String, String)>) -> Self {
        ProcessGit { env, ..self }
    }

    /// The same git, which waits `wait` for the end of the output once git has ended.
    #[cfg(test)]
    fn with_output_wait(self, wait: Duration) -> Self {
        ProcessGit {
            output_wait: wait,
            ..self
        }
    }
}

impl GitClient for ProcessGit {
    /// Runs git in the folder of the call (also its current folder, so that git never works
    /// elsewhere), in a console of its own, without input, output and errors in the same pipe,
    /// read apart so that a git that writes a lot is not blocked on a full pipe.
    fn run(&self, call: &GitCall) -> Result<GitOutput, GitCallError> {
        let (mut reader, writer) = io::pipe().map_err(not_started)?;
        // before git starts: none of its descendants started earlier
        let started = seconds_since_epoch();
        let mut child = Command::new(&self.program)
            .args(["-c", "safe.directory=*", "-c", "core.autocrlf=false", "-C"])
            .arg(&call.dir)
            .args(&call.args)
            .current_dir(&call.dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("LC_ALL", "C")
            .envs(call.ssh_command.iter().map(|ssh| ("GIT_SSH_COMMAND", ssh)))
            .envs(self.env.iter().cloned())
            .stdin(Stdio::null())
            .stdout(writer.try_clone().map_err(not_started)?)
            .stderr(writer)
            .creation_flags(OWN_HIDDEN_CONSOLE)
            .spawn()
            .map_err(not_started)?;
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut output = Vec::new();
            let _ = (&mut reader).take(MAX_OUTPUT).read_to_end(&mut output);
            let _ = io::copy(&mut reader, &mut io::sink());
            let _ = sender.send(output);
        });
        let deadline = Instant::now() + call.timeout;
        let status = loop {
            if let Some(status) = child.try_wait().map_err(not_started)? {
                break status;
            }
            if Instant::now() >= deadline {
                stop_with_children(&mut child, started);
                return Err(GitCallError::NoAnswer);
            }
            thread::sleep(POLL);
        };
        // a child of git may keep the output open: it is then abandoned
        let output = receiver.recv_timeout(self.output_wait).unwrap_or_default();
        Ok(GitOutput {
            // on Windows, a process always has an exit code
            code: status.code().unwrap_or_default(),
            output: String::from_utf8_lossy(&output).into_owned(),
        })
    }
}

/// Now, in whole seconds since the Unix epoch, like the starts of the processes listed.
fn seconds_since_epoch() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// git could not be started, for `error`.
fn not_started(error: io::Error) -> GitCallError {
    GitCallError::NotStarted {
        reason: error.to_string(),
    }
}

/// Stops `child`, started at `started` (seconds since the Unix epoch), and its descendants
/// (the launcher `git.exe` of Git for Windows starts the real git, which starts ssh or a
/// shell), as [`stop_descendants`] does.
fn stop_with_children(child: &mut Child, started: u64) {
    let root = Pid::from_u32(child.id());
    let _ = System::new().map(|system| {
        stop_descendants(
            root,
            started,
            &mut SystemProcesses {
                system,
                root: &mut *child,
            },
        );
    });
    let _ = child.kill();
    let _ = child.wait();
}

/// A process of a list of the processes of the machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Listed {
    pid: Pid,
    parent: Option<Pid>,
    /// When it started, in seconds since the Unix epoch (0 if unknown).
    start: u64,
}

/// The processes of the machine: listed, and stopped one by one.
trait Processes {
    /// The processes running now.
    fn list(&mut self) -> Vec<Listed>;
    /// Stops the process `pid`.
    fn kill(&mut self, pid: Pid);
}

/// The processes of the machine, read through sysinfo, `root` being the git started.
struct SystemProcesses<'a> {
    system: System,
    root: &'a mut Child,
}

impl Processes for SystemProcesses<'_> {
    fn list(&mut self) -> Vec<Listed> {
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::All,
            true,
            ProcessRefreshKind::nothing(),
        );
        self.system
            .processes()
            .iter()
            .map(|(&pid, process)| Listed {
                pid,
                parent: process.parent(),
                start: process.start_time(),
            })
            .collect()
    }

    /// Stops `pid`: the root through its handle, which keeps its identifier from being
    /// reused and needs no list; the others with `taskkill`, if they are in the last list.
    fn kill(&mut self, pid: Pid) {
        if pid == Pid::from_u32(self.root.id()) {
            let _ = self.root.kill();
        } else {
            self.system.process(pid).map(|process| process.kill());
        }
    }
}

/// Lists of the processes read at most by a stop.
const STOP_ROUNDS: usize = 10;

/// Stops `root`, started at `started` (seconds since the Unix epoch), then its descendants.
///
/// The root is stopped first, so that it starts nothing more. The processes are then listed
/// again after each round of stops, the processes already stopped still counting as
/// parents, so that a descendant started during the stop is stopped too, until a list shows
/// no new descendant, [`STOP_ROUNDS`] lists at most.
///
/// A process counts as a descendant only if it started no earlier than its parent: a
/// process whose parent identifier was reused by git or one of its descendants is never
/// stopped, nor a process whose start is unknown (0).
///
/// Limits:
/// - a process whose parent had already ended before the stop is not reached (Backlog task
///   TASK-44);
/// - an identifier reused between the list and the stop of its process is stopped;
/// - the start is known to the second: an earlier owner of an identifier, started in the
///   same second as its new owner, counts as a child of it.
///
/// Worst duration: [`STOP_ROUNDS`] lists of all the processes of the machine (a few tens of
/// milliseconds each, more on a busy machine), and one `taskkill.exe` started per
/// descendant (stopped once each: about 0.1 s, several seconds on a busy machine).
fn stop_descendants(root: Pid, started: u64, processes: &mut impl Processes) {
    processes.kill(root);
    let mut tree = vec![(root, started)];
    for _ in 0..STOP_ROUNDS {
        let found = descendants(&tree, &processes.list());
        if found.is_empty() {
            break;
        }
        for &(pid, _) in &found {
            processes.kill(pid);
        }
        tree.extend(found);
    }
}

/// The processes of `listed` that descend from those of `tree` (identifier and start), one
/// generation after the other, without those of `tree`.
fn descendants(tree: &[(Pid, u64)], listed: &[Listed]) -> Vec<(Pid, u64)> {
    let mut known = tree.to_vec();
    let mut found = Vec::new();
    loop {
        let generation: Vec<(Pid, u64)> = listed
            .iter()
            .filter(|process| known.iter().all(|&(pid, _)| pid != process.pid))
            .filter(|process| {
                known
                    .iter()
                    .any(|&(pid, start)| process.parent == Some(pid) && process.start >= start)
            })
            .map(|process| (process.pid, process.start))
            .collect();
        if generation.is_empty() {
            return found;
        }
        known.extend(&generation);
        found.extend(generation);
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::iter;
    use std::path::{Path, PathBuf};
    use std::process::{Child, Command, Stdio};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::backup::BackupTrigger;
    use d2r_app::backup::git_sync::{
        GitCall, GitCallError, GitClient, GitOutput, GitStatus, GitSync,
    };
    use d2r_app::saves_write_lock::SavesWriteLock;
    use d2r_app::settings::{AppSettings, ConfiguredSettings};
    use sysinfo::{Pid, ProcessesToUpdate, System};

    use super::{
        Listed, ProcessGit, Processes, SystemProcesses, seconds_since_epoch, stop_descendants,
    };
    use crate::fs_save_store::FsSaveStore;
    use crate::json_settings_store::JsonSettingsStore;
    use crate::system_clock::SystemClock;
    use tempfile::TempDir;

    /// Environment that isolates git from the configuration of the machine: no system nor
    /// global configuration, no repository looked for above the temporary folder.
    fn isolation(dir: &TempDir) -> Vec<(String, String)> {
        let global = dir.path().join("gitconfig-global");
        fs::write(&global, "").expect("global configuration");
        let home = dir.path().join("home");
        fs::create_dir_all(&home).expect("home");
        let path = |path: &Path| path.display().to_string();
        vec![
            ("GIT_CONFIG_NOSYSTEM".to_owned(), "1".to_owned()),
            ("GIT_CONFIG_GLOBAL".to_owned(), path(&global)),
            ("GIT_CEILING_DIRECTORIES".to_owned(), path(dir.path())),
            ("HOME".to_owned(), path(&home)),
            // without an address to guess: without identity, git refuses to commit
            ("EMAIL".to_owned(), String::new()),
        ]
    }

    /// The git of the `PATH`, isolated in `dir`.
    fn git(dir: &TempDir) -> ProcessGit {
        ProcessGit::new(" ").with_env(isolation(dir))
    }

    /// A call of `git <args>` in `dir`, 10 seconds at most.
    fn call(dir: &Path, args: &[&str]) -> GitCall {
        GitCall {
            dir: dir.to_path_buf(),
            args: args.iter().map(|&arg| arg.to_owned()).collect(),
            ssh_command: None,
            timeout: Duration::from_secs(10),
        }
    }

    /// A call of the shell command `script` through a git alias, in `dir`.
    fn shell(dir: &Path, script: &str) -> GitCall {
        call(dir, &["-c", &format!("alias.test=!{script}"), "test"])
    }

    /// Runs `git <args>` in `dir`, a folder of the test, isolated like [`isolation`]; its
    /// output, which must succeed.
    fn setup(temp: &TempDir, dir: &Path, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(dir)
            .envs(isolation(temp))
            .output()
            .expect("git of the PATH");
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    }

    #[test]
    fn each_call_accepts_any_owner_never_converts_the_line_endings_and_runs_in_its_folder() {
        let dir = TempDir::new().expect("temporary folder");
        let git = git(&dir);
        let config = |key| git.run(&call(dir.path(), &["config", "--get", key]));
        assert_eq!(config("safe.directory").expect("run").output.trim(), "*");
        assert_eq!(config("core.autocrlf").expect("run").output.trim(), "false");
        let folder = git.run(&shell(dir.path(), "pwd -W")).expect("run");
        assert_eq!(
            fs::canonicalize(folder.output.trim()).expect("folder"),
            fs::canonicalize(dir.path()).expect("folder")
        );
    }

    #[test]
    fn the_output_mixes_the_errors_and_the_exit_code_is_kept() {
        let dir = TempDir::new().expect("temporary folder");
        let output = git(&dir)
            .run(&call(dir.path(), &["rev-parse", "--show-toplevel"]))
            .expect("run");
        assert_eq!(output.code, 128);
        assert!(output.output.contains("not a git repository"), "{output:?}");
    }

    #[test]
    fn git_runs_without_terminal_in_english_with_the_ssh_command_if_any() {
        let dir = TempDir::new().expect("temporary folder");
        let script = "echo \"$GIT_TERMINAL_PROMPT $LC_ALL ${GIT_SSH_COMMAND-none}\"";
        let git = git(&dir);
        let without = git.run(&shell(dir.path(), script)).expect("run");
        assert_eq!(
            without,
            GitOutput {
                code: 0,
                output: "0 C none\n".to_owned()
            }
        );
        let with_key = GitCall {
            ssh_command: Some("ssh -i 'key'".to_owned()),
            ..shell(dir.path(), script)
        };
        assert_eq!(
            git.run(&with_key).expect("run").output,
            "0 C ssh -i 'key'\n"
        );
    }

    #[test]
    fn git_reads_nothing_from_the_console() {
        let dir = TempDir::new().expect("temporary folder");
        let read = GitCall {
            timeout: Duration::from_secs(5),
            ..shell(dir.path(), "cat")
        };
        assert_eq!(git(&dir).run(&read).expect("run").code, 0);
    }

    /// Prints the identifiers of the processes attached to the console of the script, nothing
    /// without console.
    const CONSOLE_PROCESSES: &str = r#"
Add-Type -Namespace Probe -Name Console -MemberDefinition '[DllImport("kernel32.dll")] public static extern uint GetConsoleProcessList(uint[] list, uint count);'
$list = New-Object uint32[] 256
$count = [Probe.Console]::GetConsoleProcessList($list, 256)
if ($count -gt 0) { ($list[0..($count - 1)]) -join ' ' }
"#;

    #[test]
    fn git_and_its_children_have_their_own_console() {
        let dir = TempDir::new().expect("temporary folder");
        fs::write(dir.path().join("console.ps1"), CONSOLE_PROCESSES).expect("script");
        let listed = GitCall {
            timeout: Duration::from_secs(60),
            ..shell(
                dir.path(),
                "powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass -File console.ps1",
            )
        };
        let output = git(&dir).run(&listed).expect("run");
        assert_eq!(output.code, 0, "{output:?}");
        let attached: Vec<u32> = output
            .output
            .split_whitespace()
            .map(|pid| pid.parse().expect("process identifier"))
            .collect();
        // a console of their own: the Ctrl+C and the closing of the console of the backend
        // do not reach them
        assert!(!attached.is_empty(), "{output:?}");
        assert!(!attached.contains(&std::process::id()), "{output:?}");
    }

    #[test]
    fn only_the_first_8000_bytes_of_the_output_are_kept() {
        let dir = TempDir::new().expect("temporary folder");
        let output = git(&dir)
            .run(&shell(dir.path(), "printf '%09000d' 0; exit 3"))
            .expect("run");
        assert_eq!((output.code, output.output.len()), (3, 8000));
    }

    #[test]
    fn a_missing_git_or_folder_is_not_started() {
        let dir = TempDir::new().expect("temporary folder");
        let missing = ProcessGit::new(&dir.path().join("absent.exe").display().to_string());
        let not_started = |result| matches!(result, Err(GitCallError::NotStarted { .. }));
        assert!(not_started(missing.run(&call(dir.path(), &["--version"]))));
        let absent = dir.path().join("absent");
        assert!(not_started(git(&dir).run(&call(&absent, &["--version"]))));
    }

    /// Whether the process `pid` ends within 30 seconds.
    fn ends(pid: Pid) -> bool {
        let deadline = Instant::now() + Duration::from_secs(30);
        iter::repeat_with(Instant::now)
            .take_while(|&now| now < deadline)
            .any(|_| {
                let mut system = System::new().expect("processes");
                system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
                thread::sleep(Duration::from_millis(10));
                system.process(pid).is_none()
            })
    }

    #[test]
    fn a_git_without_answer_is_stopped_with_its_children() {
        let dir = TempDir::new().expect("temporary folder");
        // the shell, a descendant of git (like ssh), gives its Windows identifier, then
        // waits a minute
        let waiting = GitCall {
            timeout: Duration::from_secs(5),
            ..shell(
                dir.path(),
                "cat /proc/$$/winpid > shell.pid; \
                 i=0; while [ $i -lt 60 ]; do sleep 1; i=$((i + 1)); done",
            )
        };
        assert_eq!(git(&dir).run(&waiting), Err(GitCallError::NoAnswer));
        let shell = fs::read_to_string(dir.path().join("shell.pid")).expect("shell started");
        let shell = Pid::from_u32(shell.trim().parse().expect("process identifier"));
        // stopped: it ends long before the end of its wait, without depending on how long
        // the stop takes on a busy machine (a few seconds)
        assert!(ends(shell));
    }

    /// What a stop asks of the processes of the machine.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Asked {
        List,
        Kill(Pid),
    }

    /// Processes driven by the test: the `n`-th list (from 0) is `lists(n)`, without the
    /// processes already stopped.
    struct FakeProcesses<L: FnMut(usize) -> Vec<Listed>> {
        lists: L,
        asked: Vec<Asked>,
    }

    impl<L: FnMut(usize) -> Vec<Listed>> FakeProcesses<L> {
        fn new(lists: L) -> Self {
            FakeProcesses {
                lists,
                asked: Vec::new(),
            }
        }

        fn killed(&self) -> Vec<Pid> {
            self.asked
                .iter()
                .filter_map(|asked| match asked {
                    Asked::Kill(pid) => Some(*pid),
                    Asked::List => None,
                })
                .collect()
        }

        fn listed(&self) -> usize {
            self.asked
                .iter()
                .filter(|&&asked| asked == Asked::List)
                .count()
        }
    }

    impl<L: FnMut(usize) -> Vec<Listed>> Processes for FakeProcesses<L> {
        fn list(&mut self) -> Vec<Listed> {
            let killed = self.killed();
            let served = self.listed();
            let listed = (self.lists)(served);
            self.asked.push(Asked::List);
            listed
                .into_iter()
                .filter(|process| !killed.contains(&process.pid))
                .collect()
        }

        fn kill(&mut self, pid: Pid) {
            self.asked.push(Asked::Kill(pid));
        }
    }

    /// The process `pid`, child of `parent`, started at `start`.
    fn process(pid: u32, parent: u32, start: u64) -> Listed {
        Listed {
            pid: Pid::from_u32(pid),
            parent: Some(Pid::from_u32(parent)),
            start,
        }
    }

    /// The git stopped in the following tests: process 10, started at 100, child of 1.
    const ROOT: u32 = 10;
    const ROOT_START: u64 = 100;

    /// `pids` as process identifiers, sorted.
    fn pids(pids: &[u32]) -> Vec<Pid> {
        pids.iter().map(|&pid| Pid::from_u32(pid)).collect()
    }

    /// `killed`, sorted.
    fn sorted(mut killed: Vec<Pid>) -> Vec<Pid> {
        killed.sort();
        killed
    }

    #[test]
    fn a_descendant_started_after_the_processes_were_listed_is_stopped_too() {
        // the real git (11) starts ssh (12) once the first list has been read
        let mut processes = FakeProcesses::new(|n| {
            let mut listed = vec![process(ROOT, 1, ROOT_START), process(11, ROOT, 100)];
            if n > 0 {
                listed.push(process(12, 11, 101));
            }
            listed
        });
        stop_descendants(Pid::from_u32(ROOT), ROOT_START, &mut processes);
        assert_eq!(
            sorted(processes.killed()),
            pids(&[ROOT, 11, 12]),
            "{:?}",
            processes.asked
        );
        // the third list shows nothing new: the stop ends there
        assert_eq!(processes.listed(), 3, "{:?}", processes.asked);
    }

    #[test]
    fn the_root_is_stopped_before_its_descendants_are_looked_for() {
        let mut processes =
            FakeProcesses::new(|_| vec![process(ROOT, 1, ROOT_START), process(11, ROOT, 100)]);
        stop_descendants(Pid::from_u32(ROOT), ROOT_START, &mut processes);
        // stopped first, it cannot start other processes during the stop
        assert_eq!(
            processes.asked.first(),
            Some(&Asked::Kill(Pid::from_u32(ROOT))),
            "{:?}",
            processes.asked
        );
    }

    #[test]
    fn a_process_started_before_the_process_its_parent_identifier_names_is_never_stopped() {
        // 20 and 21 were started by earlier owners of the identifiers 10 and 11, reused
        // since by git and its child
        let mut processes = FakeProcesses::new(|_| {
            vec![
                process(ROOT, 1, ROOT_START),
                process(11, ROOT, 100),
                process(20, ROOT, 90),
                process(21, 11, 99),
                process(22, 20, 100),
            ]
        });
        stop_descendants(Pid::from_u32(ROOT), ROOT_START, &mut processes);
        assert_eq!(
            sorted(processes.killed()),
            pids(&[ROOT, 11]),
            "{:?}",
            processes.asked
        );
    }

    #[test]
    fn the_stop_ends_even_if_new_descendants_keep_appearing() {
        // each list shows one more generation: a child of the previous one
        let mut processes = FakeProcesses::new(|n| {
            let generations = u32::try_from(n).expect("few lists") + 1;
            iter::once(process(ROOT, 1, ROOT_START))
                .chain((1..=generations).map(|g| process(ROOT + g, ROOT + g - 1, ROOT_START)))
                .collect()
        });
        stop_descendants(Pid::from_u32(ROOT), ROOT_START, &mut processes);
        assert!(processes.listed() <= 10, "{:?}", processes.asked);
    }

    /// The git of the `PATH`, isolated in `dir`, whose shell (its descendant) waits 20 seconds.
    fn sleeping_git(dir: &TempDir) -> Child {
        Command::new("git")
            .args(["-c", "alias.test=!sleep 20", "test"])
            .current_dir(dir.path())
            .envs(isolation(dir))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("git of the PATH")
    }

    #[test]
    fn the_real_git_is_stopped_although_no_list_was_read() {
        let dir = TempDir::new().expect("temporary folder");
        let started = seconds_since_epoch();
        let mut child = sleeping_git(&dir);
        let root = Pid::from_u32(child.id());
        let mut processes = SystemProcesses {
            system: System::new().expect("processes"),
            root: &mut child,
        };
        processes.kill(root);
        let deadline = Instant::now() + Duration::from_secs(5);
        let stopped = iter::repeat_with(Instant::now)
            .take_while(|&now| now < deadline)
            .any(|_| {
                thread::sleep(Duration::from_millis(10));
                processes.root.try_wait().expect("state").is_some()
            });
        // the descendants, and the root if it is still there, so that nothing outlives the
        // test
        stop_descendants(root, started, &mut processes);
        let _ = child.kill();
        let _ = child.wait();
        assert!(stopped);
    }

    #[test]
    fn the_clock_of_the_stop_is_the_one_of_the_starts_of_the_listed_processes() {
        let dir = TempDir::new().expect("temporary folder");
        let before = seconds_since_epoch();
        let mut child = sleeping_git(&dir);
        let after = seconds_since_epoch();
        let root = Pid::from_u32(child.id());
        let mut processes = SystemProcesses {
            system: System::new().expect("processes"),
            root: &mut child,
        };
        let start = processes
            .list()
            .iter()
            .find(|process| process.pid == root)
            .map(|process| process.start);
        stop_descendants(root, before, &mut processes);
        let _ = child.wait();
        // its descendants, started after it, are not taken for older processes
        assert!(
            start.is_some_and(|start| (before..=after).contains(&start)),
            "{start:?} {before} {after}"
        );
    }

    #[test]
    fn an_output_kept_open_by_a_child_is_abandoned() {
        let dir = TempDir::new().expect("temporary folder");
        let git = git(&dir).with_output_wait(Duration::from_millis(500));
        let output = git
            .run(&shell(dir.path(), "echo lost; (sleep 3 &); exit 1"))
            .expect("run");
        assert_eq!(
            output,
            GitOutput {
                code: 1,
                output: String::new()
            }
        );
    }

    /// Commits and pushes in English with the git of the `PATH`, isolated in `dir`, with the
    /// files, the clock and the settings of the machine kept in `dir`.
    fn sync(dir: &TempDir) -> GitSync<ProcessGit, FsSaveStore, SystemClock, JsonSettingsStore> {
        sync_with(dir, git(dir))
    }

    /// Like [`sync`], through `git`.
    fn sync_with(
        dir: &TempDir,
        git: ProcessGit,
    ) -> GitSync<ProcessGit, FsSaveStore, SystemClock, JsonSettingsStore> {
        let store = JsonSettingsStore::new(dir.path().join("settings.json"));
        let configured = ConfiguredSettings {
            saves_dir: dir.path().join("saves").display().to_string(),
            language: "en".to_owned(),
            ..ConfiguredSettings::default()
        };
        let data = store.data_dir();
        let settings = Arc::new(AppSettings::new(&configured, store, PathBuf::new));
        GitSync::new(
            settings,
            git,
            FsSaveStore,
            SystemClock::local(),
            data,
            false,
            SavesWriteLock::default(),
        )
    }

    /// A repository `repo` with an identity or not, and its folder `saves` holding a save.
    fn repository(temp: &TempDir, identity: bool) -> (PathBuf, PathBuf) {
        let repo = temp.path().join("repo");
        fs::create_dir(&repo).expect("repo");
        setup(temp, &repo, &["init", "--quiet", "-b", "main"]);
        if identity {
            setup(temp, &repo, &["config", "user.name", "Test"]);
            setup(
                temp,
                &repo,
                &["config", "user.email", "test@example.invalid"],
            );
        }
        let saves = repo.join("saves");
        fs::create_dir(&saves).expect("saves");
        fs::write(saves.join("Azula.d2s"), "v1").expect("save");
        (repo, saves)
    }

    #[test]
    fn only_the_folder_of_the_saves_is_committed_then_pushed_to_the_upstream() {
        let temp = TempDir::new().expect("temporary folder");
        let (repo, saves) = repository(&temp, true);
        fs::write(repo.join("notes.txt"), "outside the saves").expect("notes");
        setup(&temp, &repo, &["add", "notes.txt"]);
        setup(&temp, &repo, &["commit", "--quiet", "-m", "init"]);
        let sync = sync(&temp);

        // without upstream: commit, no push
        fs::write(saves.join("Azula.d2s"), "v2").expect("save");
        let detected = sync.detect(&saves);
        assert_eq!(
            (detected.branch.as_deref(), detected.upstream.as_deref()),
            (Some("main"), None)
        );
        let committed = sync.commit_and_push(&saves, BackupTrigger::Manual, "Copie {trigger}");
        assert_eq!(committed.status, GitStatus::Committed);
        assert!(committed.commit.is_some());

        // with origin/main, a bare repository of the test: the waiting commits are pushed
        let remote = temp.path().join("remote.git");
        setup(
            &temp,
            temp.path(),
            &["init", "--quiet", "--bare", "-b", "main", "remote.git"],
        );
        setup(
            &temp,
            &repo,
            &["remote", "add", "origin", &remote.display().to_string()],
        );
        setup(&temp, &repo, &["push", "--quiet", "-u", "origin", "main"]);
        assert_eq!(sync.detect(&saves).upstream.as_deref(), Some("origin/main"));
        assert_eq!(
            sync.commit_and_push(&saves, BackupTrigger::Daily, "")
                .status,
            GitStatus::Nothing
        );

        // a new file, and a staged file outside the folder: only the saves are committed
        fs::write(saves.join("Ella.d2s"), "e1").expect("save");
        fs::write(repo.join("notes.txt"), "changed").expect("notes");
        setup(&temp, &repo, &["add", "notes.txt"]);
        let pushed = sync.commit_and_push(&saves, BackupTrigger::Game, "");
        assert_eq!(pushed.status, GitStatus::Pushed, "{pushed:?}");
        let files = setup(&temp, &repo, &["show", "--name-only", "--format=", "HEAD"]);
        assert_eq!(files, "saves/Ella.d2s");
        assert_eq!(
            setup(&temp, &repo, &["status", "--porcelain"]),
            "M  notes.txt"
        );
        assert_eq!(
            setup(&temp, &repo, &["rev-parse", "HEAD"]),
            setup(&temp, &remote, &["rev-parse", "main"])
        );
        // the default message of the interface language, English here
        assert!(setup(&temp, &repo, &["log", "-1", "--format=%s"]).starts_with("D2R backup of "));
        assert_eq!(
            setup(&temp, &repo, &["log", "-1", "--skip=1", "--format=%s"]),
            "Copie Manual"
        );
    }

    #[test]
    fn the_safety_copies_and_the_temporary_files_are_neither_added_nor_committed() {
        let temp = TempDir::new().expect("temporary folder");
        let (repo, saves) = repository(&temp, true);
        fs::write(saves.join("Azula.d2s.bak"), "v0").expect("safety copy");
        fs::write(saves.join("SharedStashSoftCoreV2.d2i.BAK"), "stash").expect("safety copy");
        fs::create_dir(saves.join("Archive")).expect("archive");
        fs::write(saves.join("Archive").join("MuleA.d2s.tmp"), "half").expect("temporary");
        let sync = sync(&temp);
        let committed = sync.commit_and_push(&saves, BackupTrigger::Manual, "");
        assert_eq!(committed.status, GitStatus::Committed, "{committed:?}");
        assert_eq!(
            setup(&temp, &repo, &["show", "--name-only", "--format=", "HEAD"]),
            "saves/Azula.d2s"
        );
        // left untracked, not staged
        assert_eq!(
            setup(
                &temp,
                &repo,
                &["status", "--porcelain", "--untracked-files=all"]
            ),
            "?? saves/Archive/MuleA.d2s.tmp\n?? saves/Azula.d2s.bak\n\
             ?? saves/SharedStashSoftCoreV2.d2i.BAK"
        );
        // a change of a safety copy alone: nothing to commit
        fs::write(saves.join("Azula.d2s.bak"), "v1").expect("safety copy");
        assert_eq!(
            sync.commit_and_push(&saves, BackupTrigger::Manual, "")
                .status,
            GitStatus::Nothing
        );
    }

    #[test]
    fn the_folder_of_the_set_aside_versions_is_neither_added_nor_committed() {
        let temp = TempDir::new().expect("temporary folder");
        let (repo, saves) = repository(&temp, true);
        let sync = sync(&temp);
        assert_eq!(
            sync.commit_and_push(&saves, BackupTrigger::Manual, "")
                .status,
            GitStatus::Committed
        );
        // a restore: the current version moved into the set-aside folder, the restored one
        // written in its place
        let set_aside = saves.join("Backup").join("20261216").join("Azula-143012");
        fs::create_dir_all(&set_aside).expect("set aside");
        fs::rename(saves.join("Azula.d2s"), set_aside.join("Azula.d2s")).expect("moved");
        fs::write(saves.join("Azula.d2s"), "v0").expect("restored");
        let committed = sync.commit_and_push(&saves, BackupTrigger::Manual, "");
        assert_eq!(committed.status, GitStatus::Committed, "{committed:?}");
        assert_eq!(
            setup(&temp, &repo, &["show", "--name-only", "--format=", "HEAD"]),
            "saves/Azula.d2s"
        );
        assert_eq!(
            setup(
                &temp,
                &repo,
                &["status", "--porcelain", "--untracked-files=all"]
            ),
            "?? saves/Backup/20261216/Azula-143012/Azula.d2s"
        );
        // a save at its top: a user archive folder, committed
        fs::write(saves.join("Backup").join("Mule.d2s"), "mule").expect("mule");
        let archived = sync.commit_and_push(&saves, BackupTrigger::Manual, "");
        assert_eq!(archived.status, GitStatus::Committed, "{archived:?}");
        assert_eq!(
            setup(
                &temp,
                &repo,
                &["status", "--porcelain", "--untracked-files=all"]
            ),
            ""
        );
    }

    #[test]
    fn without_key_the_push_runs_ssh_without_question() {
        let temp = TempDir::new().expect("temporary folder");
        let (repo, saves) = repository(&temp, true);
        setup(
            &temp,
            &repo,
            &["commit", "--quiet", "--allow-empty", "-m", "init"],
        );
        setup(
            &temp,
            &repo,
            &["remote", "add", "origin", "ssh://git@d2r.invalid/saves.git"],
        );
        setup(
            &temp,
            &repo,
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
        );
        setup(&temp, &repo, &["branch", "--quiet", "-u", "origin/main"]);
        // a fake ssh, a function exported to the shell that runs GIT_SSH_COMMAND (git puts its
        // own ssh first in the PATH; a command with spaces goes through this shell): it writes
        // its arguments and refuses, without network
        let arguments = temp.path().join("ssh-arguments.txt");
        let target = arguments.display().to_string().replace('\\', "/");
        let mut env = isolation(&temp);
        env.push((
            "BASH_FUNC_ssh%%".to_owned(),
            format!("() {{ echo \"$@\" > '{target}'; return 255; }}"),
        ));
        let git = ProcessGit::new(" ").with_env(env);

        let pushed = sync_with(&temp, git).commit_and_push(&saves, BackupTrigger::Manual, "");
        assert_eq!(pushed.status, GitStatus::Error, "{pushed:?}");
        // empty if the fake ssh was not launched
        let ssh = fs::read_to_string(&arguments).unwrap_or_default();
        assert!(ssh.starts_with("-o BatchMode=yes "), "{ssh:?} {pushed:?}");
        assert!(ssh.contains("git@d2r.invalid"), "{ssh}");
    }

    #[test]
    fn the_files_are_committed_as_they_are_even_with_autocrlf() {
        let temp = TempDir::new().expect("temporary folder");
        let (repo, saves) = repository(&temp, true);
        // Git for Windows enables autocrlf by default in its system configuration: the saves
        // must not change
        setup(&temp, &repo, &["config", "core.autocrlf", "true"]);
        fs::write(saves.join("notes.txt"), "line 1\r\nline 2\r\n").expect("notes");
        assert_eq!(
            sync(&temp)
                .commit_and_push(&saves, BackupTrigger::Manual, "")
                .status,
            GitStatus::Committed
        );
        let blob = Command::new("git")
            .args(["cat-file", "-p", "HEAD:saves/notes.txt"])
            .current_dir(&repo)
            .envs(isolation(&temp))
            .output()
            .expect("git");
        assert_eq!(blob.stdout, b"line 1\r\nline 2\r\n");
    }

    #[test]
    fn without_identity_the_commit_takes_the_fallback_one() {
        let temp = TempDir::new().expect("temporary folder");
        let (_, saves) = repository(&temp, false);
        assert_eq!(
            sync(&temp)
                .commit_and_push(&saves, BackupTrigger::Manual, "")
                .status,
            GitStatus::Committed
        );
        assert_eq!(
            setup(
                &temp,
                &saves,
                &["log", "-1", "--format=%an <%ae> | %cn <%ce>"]
            ),
            "D2R Save Manager <d2r-save-manager@localhost> | D2R Save Manager <d2r-save-manager@localhost>"
        );
    }

    #[test]
    fn the_identity_of_the_repository_is_kept() {
        let temp = TempDir::new().expect("temporary folder");
        let (_, saves) = repository(&temp, true);
        assert_eq!(
            sync(&temp)
                .commit_and_push(&saves, BackupTrigger::Manual, "")
                .status,
            GitStatus::Committed
        );
        assert_eq!(
            setup(
                &temp,
                &saves,
                &["log", "-1", "--format=%an <%ae> | %cn <%ce>"]
            ),
            "Test <test@example.invalid> | Test <test@example.invalid>"
        );
    }

    #[test]
    fn a_folder_outside_a_repository_is_reported() {
        let temp = TempDir::new().expect("temporary folder");
        let plain = temp.path().join("plain");
        fs::create_dir(&plain).expect("plain");
        let sync = sync(&temp);
        let detected = sync.detect(&plain);
        assert_eq!(
            (detected.git_found, detected.has_repo(), detected.error),
            (true, false, None)
        );
        assert_eq!(
            sync.commit_and_push(&plain, BackupTrigger::Manual, "")
                .status,
            GitStatus::Error
        );
    }
}
