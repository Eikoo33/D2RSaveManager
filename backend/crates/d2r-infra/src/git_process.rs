//! The git processes of the commit and push of the saves (`GitClient` port): the git of the
//! machine (`git` on the PATH, Git for Windows), or the one of `D2R_GIT`.

use std::io::{self, Read};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use d2r_app::backup::git_sync::{GitCall, GitCallError, GitClient, GitOutput};
use process_wrap::std::{ChildWrapper, CommandWrap, CreationFlags, JobObject};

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
        let mut command = Command::new(&self.program);
        command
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
            .stderr(writer);
        let mut child = spawn_in_job(command).map_err(not_started)?;
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut output = Vec::new();
            let _ = (&mut reader).take(MAX_OUTPUT).read_to_end(&mut output);
            let _ = io::copy(&mut reader, &mut io::sink());
            let _ = sender.send(output);
        });
        let deadline = Instant::now() + call.timeout;
        let status = loop {
            // the end of git itself, not of its job: what it started may outlive it
            if let Some(status) = child.inner_mut().try_wait().map_err(not_started)? {
                break status;
            }
            if Instant::now() >= deadline {
                stop(&mut *child);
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

/// git could not be started, for `error`.
fn not_started(error: io::Error) -> GitCallError {
    GitCallError::NotStarted {
        reason: error.to_string(),
    }
}

/// Starts `command` in a console of its own, inside a Job Object of its own: created suspended,
/// put in the job, then resumed, so that every process it starts belongs to the job, even one
/// whose parent has ended since (the launcher `git.exe` of Git for Windows starts the real git,
/// which starts ssh or a shell, which may leave a background command behind).
///
/// The job is closed without stopping anything when the child is dropped: only [`stop`] ends
/// its processes.
fn spawn_in_job(command: Command) -> io::Result<Box<dyn ChildWrapper>> {
    CommandWrap::from(command)
        .wrap(CreationFlags(OWN_HIDDEN_CONSOLE))
        .wrap(JobObject)
        .spawn()
}

/// Stops `child`, started by [`spawn_in_job`], with every process of its job, then waits for
/// their end.
fn stop(child: &mut dyn ChildWrapper) {
    let _ = child.kill();
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::iter;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    use d2r_app::backup::BackupTrigger;
    use d2r_app::backup::git_sync::{
        GitCall, GitCallError, GitClient, GitOutput, GitStatus, GitSync,
    };
    use d2r_app::saves_write_lock::SavesWriteLock;
    use d2r_app::settings::{AppSettings, ConfiguredSettings};
    use d2r_test_tag::tag;
    use sysinfo::{Pid, ProcessesToUpdate, System};

    use super::{ProcessGit, spawn_in_job, stop};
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

    #[tag(integration)]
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

    #[tag(integration)]
    #[test]
    fn the_output_mixes_the_errors_and_the_exit_code_is_kept() {
        let dir = TempDir::new().expect("temporary folder");
        let output = git(&dir)
            .run(&call(dir.path(), &["rev-parse", "--show-toplevel"]))
            .expect("run");
        assert_eq!(output.code, 128);
        assert!(output.output.contains("not a git repository"), "{output:?}");
    }

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
    #[test]
    fn only_the_first_8000_bytes_of_the_output_are_kept() {
        let dir = TempDir::new().expect("temporary folder");
        let output = git(&dir)
            .run(&shell(dir.path(), "printf '%09000d' 0; exit 3"))
            .expect("run");
        assert_eq!((output.code, output.output.len()), (3, 8000));
    }

    #[tag(unit)]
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

    #[tag(integration)]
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

    #[tag(integration)]
    #[test]
    fn an_orphan_left_by_a_git_without_answer_is_stopped_too() {
        let dir = TempDir::new().expect("temporary folder");
        // a background job whose parent, a subshell, ends at once: no longer a descendant of
        // git, it gives its Windows identifier, then waits a minute at most, like the shell
        let wait = "i=0; while [ $i -lt 60 ]; do sleep 1; i=$((i + 1)); done";
        let waiting = GitCall {
            timeout: Duration::from_secs(5),
            ..shell(
                dir.path(),
                &format!("( {{ cat /proc/$BASHPID/winpid > orphan.pid; {wait}; }} & ); {wait}"),
            )
        };
        assert_eq!(git(&dir).run(&waiting), Err(GitCallError::NoAnswer));
        let orphan = fs::read_to_string(dir.path().join("orphan.pid")).expect("orphan started");
        let orphan = Pid::from_u32(orphan.trim().parse().expect("process identifier"));
        assert!(ends(orphan));
    }

    #[tag(integration)]
    #[test]
    fn the_real_git_is_stopped_with_its_job() {
        let dir = TempDir::new().expect("temporary folder");
        // the git of the `PATH`, whose shell (its descendant) waits a minute
        let mut command = Command::new("git");
        command
            .args(["-c", "alias.test=!sleep 60", "test"])
            .current_dir(dir.path())
            .envs(isolation(&dir))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        let mut child = spawn_in_job(command).expect("git of the PATH");
        stop(&mut *child);
        // git and every process of its job have ended once the stop returns
        let ended = child.try_wait().expect("state").is_some();
        // nothing outlives the test, even if the stop failed
        let _ = child.kill();
        assert!(ended);
    }

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
    #[test]
    fn a_folder_named_backup_is_added_and_committed_like_any_other() {
        let temp = TempDir::new().expect("temporary folder");
        let (repo, saves) = repository(&temp, true);
        let sync = sync(&temp);
        assert_eq!(
            sync.commit_and_push(&saves, BackupTrigger::Manual, "")
                .status,
            GitStatus::Committed
        );
        // a save two levels down, none at its top
        let deep = saves.join("Backup").join("20261216").join("Azula-143012");
        fs::create_dir_all(&deep).expect("folders");
        fs::write(deep.join("Azula.d2s"), "v0").expect("save");
        let committed = sync.commit_and_push(&saves, BackupTrigger::Manual, "");
        assert_eq!(committed.status, GitStatus::Committed, "{committed:?}");
        assert_eq!(
            setup(&temp, &repo, &["show", "--name-only", "--format=", "HEAD"]),
            "saves/Backup/20261216/Azula-143012/Azula.d2s"
        );
        assert_eq!(
            setup(
                &temp,
                &repo,
                &["status", "--porcelain", "--untracked-files=all"]
            ),
            ""
        );
    }

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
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

    #[tag(integration)]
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
