//! Commit and push of the folder of the saves after a copy, when
//! it is in a git repository, with the git of the machine or the one of `D2R_GIT` (its
//! configuration, its credentials). Only this folder is concerned: `git add` and
//! `git commit` are limited to it (`-- .`), even if it is only a part of the repository, and
//! leave out the safety copies and the temporary files (`*.bak`, `*.tmp`). The push only takes
//! place if the current branch follows an upstream branch; a push that failed is tried again at
//! the next copy.
//!
//! The Windows service runs under the system account, which has neither the SSH key nor the
//! git identity of the user: without an identity in the repository, the commit takes a
//! fallback one, and the setting `backupGitSshKey` gives the key of the push
//! (`GIT_SSH_COMMAND`); without it, the ssh chosen by the user (`GIT_SSH_COMMAND` of the
//! environment of the backend, `core.sshCommand`) or else `ssh -o BatchMode=yes` pushes, so
//! that a passphrase or an unknown host key fails at once. The git processes are run
//! by the `GitClient` port, whose adapter lives in `d2r-infra`.
//!
//! Each git command that ends is logged at `INFO` with its arguments and its exit code
//! (`git push --quiet: 0`); a command refused is also logged at `WARN` with its code and its
//! output. The user name, password or token of an `http://` or `https://` URL is never logged.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use d2r_core::translations::{text, text_with};
use d2r_game_data::language::Language;
use serde::{Deserialize, Serialize};

use crate::backup::{BackupTrigger, CommitSaves, LEFT_OUT_EXTENSIONS};
use crate::save_store::SaveStore;
use crate::saves_write_lock::SavesWriteLock;
use crate::settings::settings_store::SettingsStore;
use crate::settings::{AppSettings, default_git_message, local_path};
use crate::time::clock::Clock;
use crate::time::local_time::DateTime;
use crate::time::timestamp::Timestamp;

/// Time limit of a git command.
const TIMEOUT: Duration = Duration::from_secs(60);
/// Time limit of a push.
const PUSH_TIMEOUT: Duration = Duration::from_secs(180);
/// ssh of the machine without question: a passphrase or an unknown host key makes the push
/// fail at once instead of waiting for the time limit.
const BATCH_SSH_COMMAND: &str = "ssh -o BatchMode=yes";
/// How long a detection is reused for the same folder (the **Backups** tab asks every 5
/// seconds).
const CACHE: Duration = Duration::from_secs(30);
/// Identity of the commits when the repository has none (the system account of the Windows
/// service has none).
const FALLBACK_IDENTITY: [&str; 4] = [
    "-c",
    "user.name=D2R Save Manager",
    "-c",
    "user.email=d2r-save-manager@localhost",
];

/// Outcome of a commit and push, written in JSON as its name.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum GitStatus {
    /// Nothing to commit nor to push.
    Nothing,
    /// Committed, not pushed (no upstream branch, or nothing ahead of it).
    Committed,
    /// Pushed.
    Pushed,
    /// Failed (git missing, not a repository, a command refused…).
    Error,
}

/// Result of a commit and push.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GitResult {
    /// Outcome.
    pub status: GitStatus,
    /// Short hash of the commit made, if any.
    pub commit: Option<String>,
    /// Error, or remark (no upstream branch).
    pub message: Option<String>,
}

impl GitStatus {
    /// Name of the outcome, as written in the API and in the logs.
    pub fn name(self) -> &'static str {
        match self {
            GitStatus::Nothing => "NOTHING",
            GitStatus::Committed => "COMMITTED",
            GitStatus::Pushed => "PUSHED",
            GitStatus::Error => "ERROR",
        }
    }
}

/// A call of git: `git -c safe.directory=* -c core.autocrlf=false -C <dir> <args>`, run in
/// `dir`, without terminal nor input, stopped with its child processes after the time limit.
/// Each call accepts a repository of another owner (`safe.directory=*`: the Windows service
/// runs under the system account, the folder belongs to the user) and never converts the
/// line endings (`core.autocrlf=false`: Git for Windows enables it by default in its system
/// configuration).
#[derive(Clone, Debug, PartialEq)]
pub struct GitCall {
    /// Folder git works in.
    pub dir: PathBuf,
    /// Arguments after `-C <dir>`: options (`-c key=value`), command and its arguments.
    pub args: Vec<String>,
    /// `GIT_SSH_COMMAND` of the process, none to keep the ssh of the machine.
    pub ssh_command: Option<String>,
    /// Time limit.
    pub timeout: Duration,
}

/// What a git command wrote (output and errors mixed, at most 8000 bytes) and its exit code.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GitOutput {
    /// Exit code.
    pub code: i32,
    /// Output and errors.
    pub output: String,
}

/// A git command that did not end. Its `Display` is an English text for the logs.
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum GitCallError {
    /// git could not be started (not found…).
    #[error("git could not be started: {reason}")]
    NotStarted {
        /// Reason given by the system.
        reason: String,
    },
    /// git did not end in time; it was stopped with its child processes.
    #[error("git did not answer in time")]
    NoAnswer,
}

/// Port to the git processes.
pub trait GitClient {
    /// Runs the call `call` and waits for its end.
    fn run(&self, call: &GitCall) -> Result<GitOutput, GitCallError>;
}

/// The git repository that holds a folder.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GitRepo {
    /// git answered.
    pub git_found: bool,
    /// Root of the repository, none if the folder is not in a repository.
    pub repo: Option<String>,
    /// Current branch, none if the head is detached or the repository empty.
    pub branch: Option<String>,
    /// Upstream branch followed (`origin/main`), none: no push.
    pub upstream: Option<String>,
    /// Message if git is missing or failed.
    pub error: Option<String>,
}

impl GitRepo {
    /// Whether the folder is in a repository.
    pub fn has_repo(&self) -> bool {
        self.repo.is_some()
    }
}

/// The last detection: folder, repository and time.
type Cached = (PathBuf, GitRepo, Timestamp);

/// Commits and pushes of the folder of the saves through `client`, the files seen by `files`,
/// at the time of `clock`, with the SSH key of `settings` and the `known_hosts` of `data_dir`.
pub struct GitSync<G, F, C, S> {
    client: G,
    files: F,
    clock: C,
    settings: Arc<AppSettings<S>>,
    data_dir: PathBuf,
    ssh_command_in_environment: bool,
    cached: Mutex<Option<Cached>>,
    /// The lock of the writes of the saves, shared with the services that write them.
    writes: SavesWriteLock,
}

impl<G: GitClient, F: SaveStore, C: Clock, S: SettingsStore> GitSync<G, F, C, S> {
    /// Commits and pushes through `client`; `data_dir` is the folder of the data of the
    /// application, where `known_hosts` keeps the fingerprints of the git servers;
    /// `ssh_command_in_environment` tells that `GIT_SSH_COMMAND` is in the environment of the
    /// backend (the ssh chosen by the user, kept for the push); the saves are read under the
    /// shared lock `writes`.
    pub fn new(
        settings: Arc<AppSettings<S>>,
        client: G,
        files: F,
        clock: C,
        data_dir: PathBuf,
        ssh_command_in_environment: bool,
        writes: SavesWriteLock,
    ) -> Self {
        GitSync {
            client,
            files,
            clock,
            settings,
            data_dir,
            ssh_command_in_environment,
            cached: Mutex::new(None),
            writes,
        }
    }

    /// Like [`GitSync::detect`], kept 30 seconds for the same folder.
    pub fn detect_cached(&self, dir: &Path) -> GitRepo {
        let now = self.clock.now();
        if let Some((cached_dir, repo, at)) = &*self.cache()
            && cached_dir == dir
            && now.saturating_duration_since(*at) < CACHE
        {
            return repo.clone();
        }
        let repo = self.detect(dir);
        *self.cache() = Some((dir.to_path_buf(), repo.clone(), now));
        repo
    }

    /// The git repository that holds `dir`, without writing anything.
    pub fn detect(&self, dir: &Path) -> GitRepo {
        let outside = GitRepo {
            git_found: true,
            repo: None,
            branch: None,
            upstream: None,
            error: None,
        };
        if !self.files.is_directory(dir) {
            return outside;
        }
        let language = self.settings.current().language;
        let Ok(top) = self.git(dir, &["rev-parse", "--show-toplevel"]) else {
            return GitRepo {
                git_found: false,
                error: Some(text(language, "git.error.notFound").to_owned()),
                ..outside
            };
        };
        if top.code != 0 {
            // « not a git repository »: the normal case, not an error
            let not_repo = top.output.to_lowercase().contains("not a git repository");
            return GitRepo {
                error: (!not_repo).then(|| top.output.trim().to_owned()),
                ..outside
            };
        }
        let root = Some(top.output.trim().to_owned());
        let answer =
            |output: GitOutput| (output.code == 0).then(|| output.output.trim().to_owned());
        let detected = self
            .git(dir, &["symbolic-ref", "--quiet", "--short", "HEAD"])
            .and_then(|branch| {
                let upstream = self.git(
                    dir,
                    &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
                )?;
                Ok((answer(branch), answer(upstream)))
            });
        match detected {
            Ok((branch, upstream)) => GitRepo {
                repo: root,
                branch,
                upstream,
                ..outside
            },
            Err(error) => GitRepo {
                git_found: false,
                repo: root,
                error: Some(self.error_text(&error, language)),
                ..outside
            },
        }
    }

    /// Commits the changes of `dir` (added, modified, deleted files) with a message made from
    /// `template`, then pushes if the branch follows an upstream branch and has commits to
    /// send (also those of a push that failed before).
    pub fn commit_and_push(&self, dir: &Path, trigger: BackupTrigger, template: &str) -> GitResult {
        let settings = self.settings.current();
        let language = settings.language;
        let key = &settings.backup.git_ssh_key;
        if !key.is_empty() && !self.files.is_regular_file(&local_path(key)) {
            let message = text_with(language, "git.error.sshKeyNotFound", &[("key", key)]);
            return error_result(message);
        }
        let repo = self.detect(dir);
        *self.cache() = None;
        if !repo.git_found || !repo.has_repo() {
            let not_repo = || text(language, "git.error.notRepository").to_owned();
            return error_result(repo.error.unwrap_or_else(not_repo));
        }
        self.commit_then_push(dir, trigger, template, repo.upstream.is_some(), language)
            .unwrap_or_else(|error| error_result(self.error_text(&error, language)))
    }

    /// The commands of [`GitSync::commit_and_push`] once the repository is known; an error
    /// if git could not run one.
    fn commit_then_push(
        &self,
        dir: &Path,
        trigger: BackupTrigger,
        template: &str,
        upstream: bool,
        language: Language,
    ) -> Result<GitResult, Failure> {
        // `git add` and `git commit -- .` read the files of the saves: under the lock of the
        // writes, released before the push, which only sends what is already committed
        let writes = self.writes.hold();
        let paths = saves_paths();
        let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
        let add = self.git(dir, &[&["add", "--all"], &paths[..]].concat())?;
        if add.code != 0 {
            return Ok(failed("git add", &add, language));
        }
        let staged = self.git(
            dir,
            &[&["diff", "--cached", "--quiet"], &paths[..]].concat(),
        )?;
        let mut commit = None;
        if staged.code == 1 {
            let local = self.clock.local_date_time(self.clock.now());
            let message = message(template, local, trigger, language);
            let origin = format!("D2R Save Manager ({})", trigger.name());
            let email = self.git(dir, &["config", "user.email"])?;
            // the account of the Windows service has no git identity: one is given
            let identity: &[&str] = if email.output.trim().is_empty() {
                &FALLBACK_IDENTITY
            } else {
                &[]
            };
            // « -- . »: only the folder of the saves is committed, even if other files of the
            // repository are staged; the files left out stay out, even if they are staged
            let committed = self.run(
                dir,
                TIMEOUT,
                identity,
                &[
                    &["commit", "--quiet", "-m", &message, "-m", &origin],
                    &paths[..],
                ]
                .concat(),
                None,
            )?;
            if committed.code != 0 {
                return Ok(failed("git commit", &committed, language));
            }
            let head = self.git(dir, &["rev-parse", "--short", "HEAD"])?;
            commit = (head.code == 0).then(|| head.output.trim().to_owned());
        } else if staged.code != 0 {
            return Ok(failed("git diff", &staged, language));
        }
        drop(writes);
        let not_pushed = if commit.is_some() {
            GitStatus::Committed
        } else {
            GitStatus::Nothing
        };
        if !upstream {
            let remark = text(language, "git.remark.noUpstream");
            return Ok(GitResult {
                status: not_pushed,
                message: commit.as_ref().map(|_| remark.to_owned()),
                commit,
            });
        }
        let ahead = self.git(dir, &["rev-list", "--count", "@{u}..HEAD"])?;
        if ahead.code == 0 && ahead.output.trim() == "0" {
            return Ok(GitResult {
                status: not_pushed,
                commit,
                message: None,
            });
        }
        let machine_ssh = self.machine_ssh(dir)?;
        let push = self.run(dir, PUSH_TIMEOUT, &[], &["push", "--quiet"], machine_ssh)?;
        if push.code != 0 {
            return Ok(GitResult {
                commit,
                ..failed("git push", &push, language)
            });
        }
        Ok(GitResult {
            status: GitStatus::Pushed,
            commit,
            message: None,
        })
    }

    /// The ssh command of the push without SSH key: none if there is a key (its command
    /// wins) or if the user chose one (`GIT_SSH_COMMAND` of the environment of the backend,
    /// `core.sshCommand`), else ssh without question.
    fn machine_ssh(&self, dir: &Path) -> Result<Option<&'static str>, Failure> {
        if self.ssh_command_in_environment || !self.settings.current().backup.git_ssh_key.is_empty()
        {
            return Ok(None);
        }
        let configured = self.git(dir, &["config", "--get", "core.sshCommand"])?;
        Ok((configured.code != 0).then_some(BATCH_SSH_COMMAND))
    }

    /// Runs `git <args>` in `dir` with the time limit of a command.
    fn git(&self, dir: &Path, args: &[&str]) -> Result<GitOutput, Failure> {
        self.run(dir, TIMEOUT, &[], args, None)
    }

    /// Runs `git <options> <args>` in `dir`, stopped after `timeout`, with the SSH
    /// key of the settings if there is one, else with `machine_ssh` (none: the ssh chosen
    /// by the machine); `args` starts with the command. The command is logged without the
    /// credentials of its URLs: at `INFO` with its exit code once it ended, at `WARN` with the
    /// cause when it did not start or did not answer.
    fn run(
        &self,
        dir: &Path,
        timeout: Duration,
        options: &[&str],
        args: &[&str],
        machine_ssh: Option<&str>,
    ) -> Result<GitOutput, Failure> {
        let key = self.settings.current().backup.git_ssh_key;
        let call = GitCall {
            dir: dir.to_path_buf(),
            args: options
                .iter()
                .chain(args)
                .map(|&arg| arg.to_owned())
                .collect(),
            ssh_command: if key.is_empty() {
                machine_ssh.map(str::to_owned)
            } else {
                Some(ssh_command(
                    &local_path(&key),
                    &self.data_dir.join("known_hosts"),
                ))
            },
            timeout,
        };
        let line = without_credentials(&call.args.join(" "));
        let output = self.client.run(&call).map_err(|error| {
            tracing::warn!("git {line}: {error}");
            Failure {
                error,
                command: args[0].to_owned(),
                timeout,
            }
        })?;
        tracing::info!("git {line}: {}", output.code);
        Ok(output)
    }

    /// Text of a git command that did not end, in `language`.
    fn error_text(&self, failure: &Failure, language: Language) -> String {
        match &failure.error {
            GitCallError::NotStarted { reason } => reason.clone(),
            GitCallError::NoAnswer => {
                let (command, seconds) = (&failure.command, failure.timeout.as_secs());
                text_with(
                    language,
                    "git.error.noAnswer",
                    &[("command", command), ("seconds", &seconds)],
                )
            }
        }
    }

    fn cache(&self) -> std::sync::MutexGuard<'_, Option<Cached>> {
        self.cached.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A git command that did not end: why, which command and its time limit.
struct Failure {
    error: GitCallError,
    command: String,
    timeout: Duration,
}

/// The paths given to `git add`, `git diff --cached` and `git commit`: the folder of the
/// saves (`-- .`) without the files left out ([`LEFT_OUT_EXTENSIONS`]: `*.bak`, `*.tmp`),
/// whatever their case (`:(exclude,icase)*.bak`), in subfolders too. The `.gitignore` and the
/// configuration of the repository of the user are not touched.
fn saves_paths() -> Vec<String> {
    let excluded = LEFT_OUT_EXTENSIONS.map(|extension| format!(":(exclude,icase)*.{extension}"));
    ["--".to_owned(), ".".to_owned()]
        .into_iter()
        .chain(excluded)
        .collect()
}

/// The command `what` refused, with its output (or its code if it wrote nothing), in
/// `language`; logged.
fn failed(what: &str, output: &GitOutput, language: Language) -> GitResult {
    let written = output.output.trim();
    tracing::warn!(
        "{what} failed ({}): {}",
        output.code,
        without_credentials(&written.replace("\r\n", "\n"))
    );
    let reason = if written.is_empty() {
        text_with(language, "git.error.exitCode", &[("code", &output.code)])
    } else {
        written.to_owned()
    };
    let message = text_with(
        language,
        "git.error.failed",
        &[("what", &what), ("reason", &reason)],
    );
    error_result(message)
}

/// `text` without the user name, password or token of its `http://` and `https://` URLs:
/// `https://user:token@host/…` becomes `https://host/…`; other URLs (`git@host:…`) are kept.
fn without_credentials(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = ["https://", "http://"]
        .iter()
        .filter_map(|scheme| rest.find(scheme).map(|at| at + scheme.len()))
        .min()
    {
        let (before, url) = rest.split_at(start);
        // the authority ends at the path or at the end of the word
        let end = url
            .find(|c: char| c == '/' || c.is_whitespace())
            .unwrap_or(url.len());
        let (authority, after) = url.split_at(end);
        kept.push_str(before);
        kept.push_str(
            authority
                .rsplit_once('@')
                .map_or(authority, |(_, host)| host),
        );
        rest = after;
    }
    kept.push_str(rest);
    kept
}

/// An error of git, without commit.
fn error_result(message: String) -> GitResult {
    GitResult {
        status: GitStatus::Error,
        commit: None,
        message: Some(message),
    }
}

impl<G: GitClient, F: SaveStore, C: Clock, S: SettingsStore> CommitSaves for GitSync<G, F, C, S> {
    fn commit_and_push(&self, dir: &Path, trigger: BackupTrigger, template: &str) -> GitResult {
        GitSync::commit_and_push(self, dir, trigger, template)
    }
}

/// The commit message of `template`: `{date}` (07/12/2026), `{time}` (22:00:00) and
/// `{trigger}` (label of `trigger` in `language`) are replaced; a blank template gives the
/// default message. `when` is the local time.
pub fn message(
    template: &str,
    when: DateTime,
    trigger: BackupTrigger,
    language: Language,
) -> String {
    let template = if template.trim().is_empty() {
        default_git_message(language)
    } else {
        template.trim()
    };
    template
        .replace(
            "{date}",
            &format!("{:02}/{:02}/{:04}", when.day, when.month, when.year),
        )
        .replace(
            "{time}",
            &format!("{:02}:{:02}:{:02}", when.hour, when.minute, when.second),
        )
        .replace("{trigger}", trigger.label(language))
}

/// The ssh command with the key `key`, without question (`BatchMode`); the host key of an
/// unknown server is accepted and kept in `known_hosts`. Paths with `/`, between apostrophes:
/// git has it read by a shell, even on Windows.
pub fn ssh_command(key: &Path, known_hosts: &Path) -> String {
    format!(
        "ssh -i {} -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=accept-new \
         -o UserKnownHostsFile={}",
        quote(key),
        quote(known_hosts)
    )
}

/// `path` with `/` separators, between apostrophes for a shell.
fn quote(path: &Path) -> String {
    let path = path
        .to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "'\\''");
    format!("'{path}'")
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, mpsc};
    use std::thread;
    use std::time::Duration;

    use d2r_game_data::language::Language::{En, Fr};
    use d2r_test_tag::tag;
    use tracing::Level;

    use super::{
        GitCall, GitCallError, GitClient, GitOutput, GitRepo, GitResult, GitStatus, GitSync,
        message, ssh_command, without_credentials,
    };
    use crate::backup::{BackupTrigger, CommitSaves};
    use crate::saves_write_lock::SavesWriteLock;
    use crate::settings::{AppSettings, BackupUpdate, ConfiguredSettings};
    use crate::testing::clock::FakeClock;
    use crate::testing::log_capture::captured;
    use crate::testing::save_store::{FakeStore, saves};
    use crate::testing::settings_store::FakeSettingsStore;
    use crate::time::local_time::DateTime;

    use BackupTrigger::{Daily, Game, GameStart, GameStop, Manual, Startup};

    /// 2026-12-07 22:05:09 at UTC+1.
    const T0: i64 = 1_796_677_509_000;
    const DATA: &str = "C:\\ProgramData\\D2RSaveManager";

    /// The paths of the commands of the commit: the folder of the saves without the files
    /// left out.
    macro_rules! paths {
        () => {
            "-- . :(exclude,icase)*.bak :(exclude,icase)*.tmp"
        };
    }

    /// Answer of the fake git.
    type Answer = Result<GitOutput, GitCallError>;

    #[tag(unit)]
    #[test]
    fn every_git_call_error_has_an_english_text_for_the_logs() {
        let texts = [
            (
                GitCallError::NotStarted {
                    reason: "program not found".to_owned(),
                },
                "git could not be started: program not found",
            ),
            (GitCallError::NoAnswer, "git did not answer in time"),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
            assert!(std::error::Error::source(&error).is_none());
        }
    }

    fn out(code: i32, output: &str) -> Answer {
        Ok(GitOutput {
            code,
            output: output.to_owned(),
        })
    }

    fn not_started(reason: &str) -> Answer {
        Err(GitCallError::NotStarted {
            reason: reason.to_owned(),
        })
    }

    /// Git whose answers depend on the command (the arguments without the leading
    /// `-c key=value` options): exact, or a prefix ending with `*`; the first matching answer
    /// wins, an unknown command succeeds without output. Its clones share the calls.
    #[derive(Clone, Default)]
    struct FakeGit {
        answers: Vec<(String, Answer)>,
        calls: Arc<Mutex<Vec<GitCall>>>,
        /// The lock watched, and whether it was held at each command.
        watched: SavesWriteLock,
        held: Arc<Mutex<Vec<(String, bool)>>>,
    }

    /// The command of `args`, without its leading options.
    fn command(args: &[String]) -> String {
        let mut args = args;
        while args.first().is_some_and(|arg| arg == "-c") {
            args = &args[2..];
        }
        args.join(" ")
    }

    impl FakeGit {
        /// Git of a repository on `main` that follows `origin/main`, with a change to commit
        /// and a commit to push; `overrides` come first.
        fn flow(overrides: Vec<(&str, Answer)>) -> Self {
            let flow = [
                ("rev-parse --show-toplevel", out(0, "/depot\n")),
                ("symbolic-ref --quiet --short HEAD", out(0, "main\n")),
                (
                    "rev-parse --abbrev-ref --symbolic-full-name @{u}",
                    out(0, "origin/main\n"),
                ),
                (concat!("diff --cached --quiet ", paths!()), out(1, "")),
                ("config user.email", out(0, "moi@example.invalid\n")),
                ("rev-parse --short HEAD", out(0, "abc1234\n")),
                ("rev-list --count @{u}..HEAD", out(0, "1\n")),
            ];
            FakeGit {
                answers: overrides
                    .into_iter()
                    .chain(flow)
                    .map(|(command, answer)| (command.to_owned(), answer))
                    .collect(),
                ..FakeGit::default()
            }
        }

        /// The same git, noting whether `lock` is held at each command.
        fn watching(self, lock: &SavesWriteLock) -> Self {
            FakeGit {
                watched: lock.clone(),
                ..self
            }
        }

        /// Each command asked, without its leading options, and whether the watched lock was
        /// held then.
        fn held(&self) -> Vec<(String, bool)> {
            self.held.lock().expect("held").clone()
        }

        /// Git that cannot be started.
        fn missing() -> Self {
            FakeGit::flow(vec![("*", not_started("program not found"))])
        }

        fn calls(&self) -> Vec<GitCall> {
            self.calls.lock().expect("calls").clone()
        }

        /// The commands asked, without their leading options.
        fn commands(&self) -> Vec<String> {
            self.calls()
                .iter()
                .map(|call| command(&call.args))
                .collect()
        }
    }

    impl GitClient for FakeGit {
        fn run(&self, call: &GitCall) -> Result<GitOutput, GitCallError> {
            self.calls.lock().expect("calls").push(call.clone());
            let asked = command(&call.args);
            self.held
                .lock()
                .expect("held")
                .push((asked.clone(), self.watched.is_held()));
            self.answers
                .iter()
                .find(|(command, _)| match command.strip_suffix('*') {
                    Some(prefix) => asked.starts_with(prefix),
                    None => asked == *command,
                })
                .map_or_else(|| out(0, ""), |(_, answer)| answer.clone())
        }
    }

    type Sync = GitSync<FakeGit, FakeStore, FakeClock, FakeSettingsStore>;

    /// Settings in `language`, with the SSH key `key`.
    fn settings(language: &str, key: &str) -> Arc<AppSettings<FakeSettingsStore>> {
        let configured = ConfiguredSettings {
            saves_dir: "saves".to_owned(),
            language: language.to_owned(),
            ..ConfiguredSettings::default()
        };
        let settings = AppSettings::new(&configured, FakeSettingsStore::empty(), PathBuf::new);
        settings
            .update_backup(&BackupUpdate {
                git_ssh_key: Some(key.to_owned()),
                ..BackupUpdate::default()
            })
            .expect("valid");
        Arc::new(settings)
    }

    /// Commits and pushes in English, without SSH key, through `git`, of the folder `saves`
    /// holding the file `key`; the clock is still at [`T0`], at UTC+1.
    fn sync(git: &FakeGit) -> Sync {
        sync_with(git, settings("en", ""), FakeClock::new(T0, 0))
    }

    fn sync_with(
        git: &FakeGit,
        settings: Arc<AppSettings<FakeSettingsStore>>,
        clock: FakeClock,
    ) -> Sync {
        sync_under(git, settings, clock, &SavesWriteLock::default())
    }

    /// Like [`sync_with`], the saves read under the lock of the writes `writes`.
    fn sync_under(
        git: &FakeGit,
        settings: Arc<AppSettings<FakeSettingsStore>>,
        clock: FakeClock,
        writes: &SavesWriteLock,
    ) -> Sync {
        sync_on(git, settings, clock, writes, FakeStore::new(&["key"], &[]))
    }

    /// Like [`sync`], the files of the saves seen in `files`.
    fn sync_of(git: &FakeGit, files: FakeStore) -> Sync {
        sync_on(
            git,
            settings("en", ""),
            FakeClock::new(T0, 0),
            &SavesWriteLock::default(),
            files,
        )
    }

    /// Like [`sync_under`], the files of the saves seen in `files`.
    fn sync_on(
        git: &FakeGit,
        settings: Arc<AppSettings<FakeSettingsStore>>,
        clock: FakeClock,
        writes: &SavesWriteLock,
        files: FakeStore,
    ) -> Sync {
        GitSync::new(
            settings,
            git.clone(),
            files,
            clock.in_zone(|_| 3600),
            PathBuf::from(DATA),
            false,
            writes.clone(),
        )
    }

    fn dir() -> PathBuf {
        PathBuf::from("saves")
    }

    fn repo(
        git_found: bool,
        root: Option<&str>,
        branch: Option<&str>,
        upstream: Option<&str>,
        error: Option<&str>,
    ) -> GitRepo {
        let owned = |text: Option<&str>| text.map(str::to_owned);
        GitRepo {
            git_found,
            repo: owned(root),
            branch: owned(branch),
            upstream: owned(upstream),
            error: owned(error),
        }
    }

    fn result(status: GitStatus, commit: Option<&str>, message: Option<&str>) -> GitResult {
        GitResult {
            status,
            commit: commit.map(str::to_owned),
            message: message.map(str::to_owned),
        }
    }

    #[tag(unit)]
    #[test]
    fn a_commit_waits_for_the_end_of_a_write_of_the_saves() {
        // a write (a move of items) holds the shared lock between its two replacements of
        // files: a commit asked meanwhile must not stage the saves before the write ends
        let writes = SavesWriteLock::default();
        let git = FakeGit::flow(vec![]);
        let sync = sync_under(&git, settings("en", ""), FakeClock::new(T0, 0), &writes);
        let staged = |git: &FakeGit| {
            git.commands()
                .iter()
                .any(|command| command.starts_with("add "))
        };
        let (done, done_rx) = mpsc::channel();
        thread::scope(|scope| {
            let write = writes.hold();
            let commit = scope.spawn(|| {
                let result = sync.commit_and_push(&dir(), Manual, "");
                let _ = done.send(());
                result
            });
            // a commit that does not wait for the write ends now, during it
            let ended = done_rx.recv_timeout(Duration::from_millis(200)).is_ok();
            let staged_during_the_write = staged(&git);
            drop(write);
            assert_eq!(commit.join().expect("commit").status, GitStatus::Pushed);
            assert!(!ended, "the commit ran during a write of the saves");
            assert!(
                !staged_during_the_write,
                "the saves were staged during a write"
            );
        });
        assert!(staged(&git));
    }

    #[tag(unit)]
    #[test]
    fn the_saves_are_staged_and_committed_under_the_lock_and_pushed_without_it() {
        // `git add` and `git commit -- .` read the files of the saves; the detection of the
        // repository and the push do not, and a long push must not hold back the writes
        let writes = SavesWriteLock::default();
        let git = FakeGit::flow(vec![]).watching(&writes);
        let sync = sync_under(&git, settings("en", ""), FakeClock::new(T0, 0), &writes);

        assert_eq!(
            sync.commit_and_push(&dir(), Manual, "").status,
            GitStatus::Pushed
        );

        let held: Vec<(String, bool)> = git.held();
        let held: Vec<(&str, bool)> = held
            .iter()
            .map(|(command, held)| {
                let name = command.split(" -m ").next().unwrap_or_default();
                (name, *held)
            })
            .collect();
        assert_eq!(
            held,
            [
                ("rev-parse --show-toplevel", false),
                ("symbolic-ref --quiet --short HEAD", false),
                ("rev-parse --abbrev-ref --symbolic-full-name @{u}", false),
                (concat!("add --all ", paths!()), true),
                (concat!("diff --cached --quiet ", paths!()), true),
                ("config user.email", true),
                ("commit --quiet", true),
                ("rev-parse --short HEAD", true),
                ("rev-list --count @{u}..HEAD", false),
                ("config --get core.sshCommand", false),
                ("push --quiet", false),
            ]
        );
        assert!(!writes.is_held());
    }

    #[tag(unit)]
    #[test]
    fn a_missing_folder_is_not_asked_to_git() {
        let git = FakeGit::flow(vec![]);
        assert_eq!(
            sync(&git).detect(Path::new("absent")),
            repo(true, None, None, None, None)
        );
        assert_eq!(git.calls(), []);
    }

    #[tag(unit)]
    #[test]
    fn a_missing_git_is_reported_in_the_language_of_the_interface() {
        let git = FakeGit::missing();
        let english = sync(&git);
        assert_eq!(
            english.detect(&dir()),
            repo(false, None, None, None, Some("git command not found"))
        );
        assert_eq!(
            english.commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Error, None, Some("git command not found"))
        );
        let french = sync_with(&git, settings("fr", ""), FakeClock::new(T0, 0));
        assert_eq!(
            french.detect(&dir()).error.as_deref(),
            Some("commande git introuvable")
        );
        // a first command without answer is also a missing git
        let silent = FakeGit::flow(vec![("*", Err(GitCallError::NoAnswer))]);
        assert!(!sync(&silent).detect(&dir()).git_found);
    }

    #[tag(unit)]
    #[test]
    fn a_folder_outside_a_repository_is_not_an_error() {
        let git = FakeGit::flow(vec![(
            "rev-parse --show-toplevel",
            out(
                128,
                "fatal: not a git repository (or any of the parent directories): .git\n",
            ),
        )]);
        let sync = sync(&git);
        let detected = sync.detect(&dir());
        assert_eq!(detected, repo(true, None, None, None, None));
        assert!(!detected.has_repo());
        assert_eq!(
            sync.commit_and_push(&dir(), Manual, ""),
            result(
                GitStatus::Error,
                None,
                Some("The saves folder is not in a git repository")
            )
        );
        assert_eq!(
            git.commands(),
            ["rev-parse --show-toplevel", "rev-parse --show-toplevel"]
        );
        let french = sync_with(&git, settings("fr", ""), FakeClock::new(T0, 0));
        assert_eq!(
            french
                .commit_and_push(&dir(), Manual, "")
                .message
                .as_deref(),
            Some("Le dossier des sauvegardes n'est pas dans un dépôt git")
        );
    }

    #[tag(unit)]
    #[test]
    fn other_errors_of_the_detection_are_reported() {
        let git = FakeGit::flow(vec![(
            "rev-parse --show-toplevel",
            out(128, " fatal: detected dubious ownership \n"),
        )]);
        let sync = sync(&git);
        let error = Some("fatal: detected dubious ownership");
        assert_eq!(sync.detect(&dir()), repo(true, None, None, None, error));
        assert_eq!(
            sync.commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Error, None, error)
        );
        // the case of the message does not matter
        let other = FakeGit::flow(vec![(
            "rev-parse --show-toplevel",
            out(128, "fatal: Not A Git Repository"),
        )]);
        assert_eq!(
            sync_with(&other, settings("en", ""), FakeClock::new(T0, 0))
                .detect(&dir())
                .error,
            None
        );
    }

    #[tag(unit)]
    #[test]
    fn the_branch_and_its_upstream_are_detected() {
        let detected = sync(&FakeGit::flow(vec![])).detect(&dir());
        assert_eq!(
            detected,
            repo(
                true,
                Some("/depot"),
                Some("main"),
                Some("origin/main"),
                None
            )
        );
        assert!(detected.has_repo());
    }

    #[tag(unit)]
    #[test]
    fn a_detached_head_without_upstream() {
        let git = FakeGit::flow(vec![
            ("symbolic-ref --quiet --short HEAD", out(1, "main")),
            (
                "rev-parse --abbrev-ref --symbolic-full-name @{u}",
                out(128, "origin/main"),
            ),
        ]);
        assert_eq!(
            sync(&git).detect(&dir()),
            repo(true, Some("/depot"), None, None, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn git_disappearing_during_the_detection() {
        let gone = FakeGit::flow(vec![("symbolic-ref *", not_started("gone"))]);
        assert_eq!(
            sync(&gone).detect(&dir()),
            repo(false, Some("/depot"), None, None, Some("gone"))
        );
        let silent = FakeGit::flow(vec![(
            "rev-parse --abbrev-ref *",
            Err(GitCallError::NoAnswer),
        )]);
        assert_eq!(
            sync(&silent).detect(&dir()).error.as_deref(),
            Some("git rev-parse: no answer after 60 s")
        );
    }

    #[tag(unit)]
    #[test]
    fn the_detection_is_kept_thirty_seconds_per_folder() {
        let git = FakeGit::flow(vec![]);
        let clock = FakeClock::new(T0, 0);
        let sync = sync_with(&git, settings("en", ""), clock.clone());
        let first = sync.detect_cached(&dir());
        assert_eq!(
            first,
            repo(
                true,
                Some("/depot"),
                Some("main"),
                Some("origin/main"),
                None
            )
        );
        let per_detection = git.calls().len();
        clock.set(T0 + 29_999);
        assert_eq!(sync.detect_cached(&dir()), first);
        assert_eq!(git.calls().len(), per_detection);
        clock.set(T0 + 30_000);
        assert_eq!(sync.detect_cached(&dir()), first);
        assert_eq!(git.calls().len(), 2 * per_detection);
        let other = saves("Mules");
        assert_eq!(
            sync.detect_cached(&other),
            repo(true, None, None, None, None)
        );
        assert_eq!(git.calls().len(), 2 * per_detection);
        assert_eq!(sync.detect_cached(&dir()), first);
        assert_eq!(git.calls().len(), 3 * per_detection);
        // a commit empties the cache
        sync.commit_and_push(&dir(), Manual, "");
        let after_commit = git.calls().len();
        sync.detect_cached(&dir());
        assert_eq!(git.calls().len(), after_commit + per_detection);
    }

    #[tag(unit)]
    #[test]
    fn the_changes_are_committed_and_pushed() {
        let git = FakeGit::flow(vec![]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Daily, "Copie {trigger}"),
            result(GitStatus::Pushed, Some("abc1234"), None)
        );
        let commands = git.commands();
        assert!(commands.contains(&concat!("add --all ", paths!()).to_owned()));
        assert!(
            commands.contains(
                &concat!(
                    "commit --quiet -m Copie Daily -m D2R Save Manager (DAILY) ",
                    paths!()
                )
                .to_owned()
            )
        );
        assert_eq!(commands.last().map(String::as_str), Some("push --quiet"));
        // the repository has an identity: none is given
        assert!(git.calls().iter().all(|call| call.args[0] != "-c"));
        // each call: in the folder, 60 s except the push
        for call in git.calls() {
            assert_eq!(call.dir, dir());
            let push = call.args == ["push", "--quiet"];
            assert_eq!(call.timeout.as_secs(), if push { 180 } else { 60 });
        }
    }

    #[tag(unit)]
    #[test]
    fn the_safety_copies_and_the_temporary_files_are_neither_added_nor_committed() {
        let git = FakeGit::flow(vec![("diff --cached --quiet *", out(1, ""))]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Daily, "Copie {trigger}"),
            result(GitStatus::Pushed, Some("abc1234"), None)
        );
        // the same paths for the three commands: a safety copy staged by hand is neither
        // seen as a change nor committed
        let commands = git.commands();
        for expected in [
            "add --all -- . :(exclude,icase)*.bak :(exclude,icase)*.tmp",
            "diff --cached --quiet -- . :(exclude,icase)*.bak :(exclude,icase)*.tmp",
            "commit --quiet -m Copie Daily -m D2R Save Manager (DAILY) \
             -- . :(exclude,icase)*.bak :(exclude,icase)*.tmp",
        ]
        .map(str::to_owned)
        {
            assert!(
                commands.contains(&expected),
                "{expected} not in {commands:?}"
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn a_folder_named_backup_is_added_and_committed_like_any_other() {
        // its save two levels down, none at its top
        let files = FakeStore::new(
            &["key", "Backup/20261216/Lydia-143012/Lydia.d2s"],
            &["Backup", "Backup/20261216", "Backup/20261216/Lydia-143012"],
        );
        let git = FakeGit::flow(vec![]);
        sync_of(&git, files).commit_and_push(&dir(), Daily, "");
        let commands = git.commands();
        let expected = concat!("add --all ", paths!()).to_owned();
        assert!(
            commands.contains(&expected),
            "{expected} not in {commands:?}"
        );
    }

    #[tag(unit)]
    #[test]
    fn without_identity_in_the_repository_a_fallback_one_is_given() {
        for email in [out(0, " \n"), out(1, "")] {
            let git = FakeGit::flow(vec![("config user.email", email)]);
            sync(&git).commit_and_push(&dir(), Manual, "");
            let commit = git
                .calls()
                .into_iter()
                .find(|call| command(&call.args).starts_with("commit"))
                .expect("commit");
            assert_eq!(
                commit.args[..5],
                [
                    "-c",
                    "user.name=D2R Save Manager",
                    "-c",
                    "user.email=d2r-save-manager@localhost",
                    "commit"
                ]
            );
        }
    }

    #[tag(unit)]
    #[test]
    fn nothing_to_commit_nor_to_push() {
        let git = FakeGit::flow(vec![
            (concat!("diff --cached --quiet ", paths!()), out(0, "")),
            ("rev-list --count @{u}..HEAD", out(0, "0\n")),
        ]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Nothing, None, None)
        );
        assert!(
            git.commands()
                .iter()
                .all(|c| !["commit", "push"].iter().any(|start| c.starts_with(start)))
        );
    }

    #[tag(unit)]
    #[test]
    fn a_commit_already_on_the_upstream_is_not_pushed() {
        let git = FakeGit::flow(vec![("rev-list --count @{u}..HEAD", out(0, " 0 "))]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Committed, Some("abc1234"), None)
        );
        assert!(!git.commands().contains(&"push --quiet".to_owned()));
    }

    #[tag(unit)]
    #[test]
    fn without_upstream_the_commit_is_not_pushed() {
        let no_upstream = (
            "rev-parse --abbrev-ref --symbolic-full-name @{u}",
            out(128, ""),
        );
        let git = FakeGit::flow(vec![no_upstream.clone()]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Manual, ""),
            result(
                GitStatus::Committed,
                Some("abc1234"),
                Some("No upstream branch: not pushed")
            )
        );
        let french = sync_with(&git, settings("fr", ""), FakeClock::new(T0, 0));
        assert_eq!(
            french
                .commit_and_push(&dir(), Manual, "")
                .message
                .as_deref(),
            Some("Pas de branche distante : pas de push")
        );
        let nothing = FakeGit::flow(vec![
            no_upstream,
            (concat!("diff --cached --quiet ", paths!()), out(0, "")),
        ]);
        assert_eq!(
            sync(&nothing).commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Nothing, None, None)
        );
        let commands = [git.commands(), nothing.commands()].concat();
        assert!(commands.iter().all(|c| {
            !["rev-list", "push"]
                .iter()
                .any(|start| c.starts_with(start))
        }));
    }

    #[tag(unit)]
    #[test]
    fn the_commits_left_by_a_failed_push_are_pushed() {
        let git = FakeGit::flow(vec![(
            concat!("diff --cached --quiet ", paths!()),
            out(0, ""),
        )]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Pushed, None, None)
        );
        // the count failed: pushed anyway
        let count = FakeGit::flow(vec![
            (concat!("diff --cached --quiet ", paths!()), out(0, "")),
            ("rev-list --count @{u}..HEAD", out(128, "0")),
        ]);
        assert_eq!(
            sync(&count).commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Pushed, None, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_commit_without_hash_is_still_pushed() {
        let git = FakeGit::flow(vec![("rev-parse --short HEAD", out(128, "abc1234"))]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Pushed, None, None)
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failure_stops_at_the_failing_command_and_is_logged() {
        let failed = |answers: Vec<(&str, Answer)>| {
            let git = FakeGit::flow(answers);
            let sync = sync(&git);
            let (result, logs) = captured(|| sync.commit_and_push(&dir(), Manual, ""));
            (result, logs, git.commands())
        };
        let (add, logs, commands) = failed(vec![(
            concat!("add --all ", paths!()),
            out(128, " fatal: index.lock exists \n"),
        )]);
        assert_eq!(
            add,
            result(
                GitStatus::Error,
                None,
                Some("git add: fatal: index.lock exists")
            )
        );
        assert_eq!(
            logs[logs.len() - 2..],
            [
                (
                    Level::INFO,
                    concat!("git add --all ", paths!(), ": 128").to_owned()
                ),
                (
                    Level::WARN,
                    "git add failed (128): fatal: index.lock exists".to_owned()
                )
            ]
        );
        assert!(commands.iter().all(|c| !c.starts_with("diff")));
        let (code, _, _) = failed(vec![(concat!("add --all ", paths!()), out(3, ""))]);
        assert_eq!(code.message.as_deref(), Some("git add: code 3"));
        let french = FakeGit::flow(vec![(concat!("add --all ", paths!()), out(3, ""))]);
        let french = sync_with(&french, settings("fr", ""), FakeClock::new(T0, 0));
        assert_eq!(
            french
                .commit_and_push(&dir(), Manual, "")
                .message
                .as_deref(),
            Some("git add : code 3")
        );
        let (diff, _, _) = failed(vec![(
            concat!("diff --cached --quiet ", paths!()),
            out(2, "boom"),
        )]);
        assert_eq!(diff.message.as_deref(), Some("git diff: boom"));
        let (commit, _, commands) = failed(vec![("commit *", out(1, "refus"))]);
        assert_eq!(
            commit,
            result(GitStatus::Error, None, Some("git commit: refus"))
        );
        assert!(commands.iter().all(|c| !c.starts_with("rev-parse --short")));
        let (push, _, _) = failed(vec![(
            "push --quiet",
            out(128, "Permission denied (publickey)."),
        )]);
        assert_eq!(
            push,
            result(
                GitStatus::Error,
                Some("abc1234"),
                Some("git push: Permission denied (publickey).")
            )
        );
    }

    #[tag(unit)]
    #[test]
    fn every_git_command_that_ends_is_logged_with_its_arguments_and_its_code() {
        let git = FakeGit::flow(vec![]);
        let sync = sync(&git);
        let (_, logs) = captured(|| sync.commit_and_push(&dir(), Daily, "Copie {trigger}"));
        let expected = [
            "git rev-parse --show-toplevel: 0",
            "git symbolic-ref --quiet --short HEAD: 0",
            "git rev-parse --abbrev-ref --symbolic-full-name @{u}: 0",
            concat!("git add --all ", paths!(), ": 0"),
            concat!("git diff --cached --quiet ", paths!(), ": 1"),
            "git config user.email: 0",
            concat!(
                "git commit --quiet -m Copie Daily -m D2R Save Manager (DAILY) ",
                paths!(),
                ": 0"
            ),
            "git rev-parse --short HEAD: 0",
            "git rev-list --count @{u}..HEAD: 0",
            "git config --get core.sshCommand: 0",
            "git push --quiet: 0",
        ]
        .map(|line| (Level::INFO, line.to_owned()));
        assert_eq!(logs, expected);
    }

    #[tag(unit)]
    #[test]
    fn a_git_command_that_does_not_start_or_does_not_answer_is_logged_with_its_cause() {
        let logged = |answers: Vec<(&str, Answer)>, message: &str| {
            let git = FakeGit::flow(answers);
            let sync = sync(&git);
            let (_, logs) = captured(|| sync.commit_and_push(&dir(), Manual, message));
            logs.last().cloned()
        };
        assert_eq!(
            logged(vec![("rev-parse --show-toplevel", not_started("gone"))], ""),
            Some((
                Level::WARN,
                "git rev-parse --show-toplevel: git could not be started: gone".to_owned()
            ))
        );
        assert_eq!(
            logged(
                vec![("commit *", Err(GitCallError::NoAnswer))],
                "see https://me:token@host/x"
            ),
            Some((
                Level::WARN,
                concat!(
                    "git commit --quiet -m see https://host/x -m D2R Save Manager (MANUAL) ",
                    paths!(),
                    ": git did not answer in time"
                )
                .to_owned()
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_credentials_of_a_url_are_never_logged() {
        let git = FakeGit::flow(vec![(
            "push --quiet",
            out(
                128,
                "fatal: unable to access 'https://me:ghp_secret@github.com/me/saves.git/'\r\n",
            ),
        )]);
        let sync = sync(&git);
        let (result, logs) =
            captured(|| sync.commit_and_push(&dir(), Manual, "see http://me@host/x"));
        assert_eq!(result.status, GitStatus::Error);
        let commit = concat!(
            "git commit --quiet -m see http://host/x -m D2R Save Manager (MANUAL) ",
            paths!(),
            ": 0"
        );
        assert!(logs.contains(&(Level::INFO, commit.to_owned())), "{logs:?}");
        assert_eq!(
            logs.last(),
            Some(&(
                Level::WARN,
                "git push failed (128): fatal: unable to access 'https://github.com/me/saves.git/'"
                    .to_owned()
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn an_output_of_several_lines_is_logged_with_its_line_feeds_without_blank_end() {
        let git = FakeGit::flow(vec![(
            "push --quiet",
            out(
                1,
                "To git@github.com:me/saves.git\r\n ! [rejected]  main -> main\nhint: pull first\r\n\r\n  \n",
            ),
        )]);
        let sync = sync(&git);
        let (_, logs) = captured(|| sync.commit_and_push(&dir(), Manual, ""));
        assert_eq!(
            logs.last(),
            Some(&(
                Level::WARN,
                "git push failed (1): To git@github.com:me/saves.git\n ! [rejected]  main -> main\n\
                 hint: pull first"
                    .to_owned()
            ))
        );
    }

    #[tag(unit)]
    #[test]
    fn the_user_name_and_the_token_of_the_http_urls_are_removed() {
        let cases = [
            ("", ""),
            ("no url here", "no url here"),
            (
                "https://github.com/me/saves.git",
                "https://github.com/me/saves.git",
            ),
            (
                "https://me:ghp_secret@github.com/me/saves.git",
                "https://github.com/me/saves.git",
            ),
            ("http://token@host", "http://host"),
            ("http://me:p@ss@host:8080/a@b", "http://host:8080/a@b"),
            (
                "from http://a:b@one.example/x to https://c@two.example done by me@home",
                "from http://one.example/x to https://two.example done by me@home",
            ),
            (
                "https://first@one.example then http://second@two.example",
                "https://one.example then http://two.example",
            ),
            ("git@github.com:me/saves.git", "git@github.com:me/saves.git"),
            (
                "ssh://git@github.com/me/saves.git",
                "ssh://git@github.com/me/saves.git",
            ),
        ];
        for (text, expected) in cases {
            assert_eq!(without_credentials(text), expected, "{text}");
        }
    }

    #[tag(unit)]
    #[test]
    fn git_disappearing_or_silent_during_the_commit_is_an_error_without_commit() {
        let gone = FakeGit::flow(vec![("add *", not_started("gone"))]);
        assert_eq!(
            sync(&gone).commit_and_push(&dir(), Manual, ""),
            result(GitStatus::Error, None, Some("gone"))
        );
        let silent = FakeGit::flow(vec![("push *", Err(GitCallError::NoAnswer))]);
        assert_eq!(
            sync(&silent).commit_and_push(&dir(), Manual, ""),
            result(
                GitStatus::Error,
                None,
                Some("git push: no answer after 180 s")
            )
        );
        let french = sync_with(&silent, settings("fr", ""), FakeClock::new(T0, 0));
        assert_eq!(
            french
                .commit_and_push(&dir(), Manual, "")
                .message
                .as_deref(),
            Some("git push : pas de réponse en 180 s")
        );
        // the command named is the one after the identity options
        let commit = FakeGit::flow(vec![
            ("config user.email", out(0, "")),
            ("commit *", Err(GitCallError::NoAnswer)),
        ]);
        assert_eq!(
            sync(&commit)
                .commit_and_push(&dir(), Manual, "")
                .message
                .as_deref(),
            Some("git commit: no answer after 60 s")
        );
    }

    #[tag(unit)]
    #[test]
    fn without_key_nor_ssh_command_of_the_user_the_push_asks_no_question() {
        let git = FakeGit::flow(vec![("config --get core.sshCommand", out(1, ""))]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Manual, "").status,
            GitStatus::Pushed
        );
        let calls = git.calls();
        let (push, others) = calls.split_last().expect("calls");
        assert_eq!(push.args, ["push", "--quiet"]);
        assert_eq!(push.ssh_command.as_deref(), Some("ssh -o BatchMode=yes"));
        assert!(others.iter().all(|call| call.ssh_command.is_none()));
    }

    #[tag(unit)]
    #[test]
    fn the_ssh_command_configured_by_the_user_is_kept() {
        let git = FakeGit::flow(vec![(
            "config --get core.sshCommand",
            out(0, "plink -batch\n"),
        )]);
        assert_eq!(
            sync(&git).commit_and_push(&dir(), Manual, "").status,
            GitStatus::Pushed
        );
        let calls = git.calls();
        let asked = calls
            .iter()
            .position(|call| call.args == ["config", "--get", "core.sshCommand"])
            .expect("asked");
        assert_eq!(asked, calls.len() - 2, "{calls:?}");
        assert!(calls.iter().all(|call| call.ssh_command.is_none()));
    }

    #[tag(unit)]
    #[test]
    fn the_ssh_command_of_the_environment_is_kept() {
        let git = FakeGit::flow(vec![("config --get core.sshCommand", out(1, ""))]);
        let sync = GitSync::new(
            settings("en", ""),
            git.clone(),
            FakeStore::new(&[], &[]),
            FakeClock::new(T0, 0),
            PathBuf::from(DATA),
            true,
            SavesWriteLock::default(),
        );
        assert_eq!(
            sync.commit_and_push(&dir(), Manual, "").status,
            GitStatus::Pushed
        );
        assert!(git.calls().iter().all(|call| call.ssh_command.is_none()));
        assert!(
            !git.commands()
                .contains(&"config --get core.sshCommand".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn the_ssh_key_is_given_to_every_call() {
        let git = FakeGit::flow(vec![]);
        let sync = sync_with(&git, settings("en", " saves\\key "), FakeClock::new(T0, 0));
        assert_eq!(
            sync.commit_and_push(&dir(), Manual, "").status,
            GitStatus::Pushed
        );
        sync.detect(&dir());
        let expected = "ssh -i 'saves/key' -o IdentitiesOnly=yes -o BatchMode=yes \
                        -o StrictHostKeyChecking=accept-new \
                        -o UserKnownHostsFile='C:/ProgramData/D2RSaveManager/known_hosts'";
        assert!(
            git.calls()
                .iter()
                .all(|call| call.ssh_command.as_deref() == Some(expected))
        ); // the key wins: the ssh command of the user is not asked
        assert!(
            !git.commands()
                .contains(&"config --get core.sshCommand".to_owned())
        );
    }

    #[tag(unit)]
    #[test]
    fn a_missing_ssh_key_is_an_error_without_running_git() {
        let git = FakeGit::flow(vec![]);
        let english = sync_with(&git, settings("en", "saves\\absent"), FakeClock::new(T0, 0));
        assert_eq!(
            english.commit_and_push(&dir(), Manual, ""),
            result(
                GitStatus::Error,
                None,
                Some("SSH key not found: saves\\absent")
            )
        );
        let french = sync_with(&git, settings("fr", "saves\\absent"), FakeClock::new(T0, 0));
        assert_eq!(
            french
                .commit_and_push(&dir(), Manual, "")
                .message
                .as_deref(),
            Some("clé SSH introuvable : saves\\absent")
        );
        assert_eq!(git.calls(), []);
    }

    #[tag(unit)]
    #[test]
    fn the_commit_message_is_dated_with_the_local_time() {
        let git = FakeGit::flow(vec![]);
        sync(&git).commit_and_push(&dir(), Manual, "{date} {time}");
        assert!(
            git.commands().contains(
                &concat!(
                    "commit --quiet -m 07/12/2026 22:05:09 -m D2R Save Manager (MANUAL) ",
                    paths!()
                )
                .to_owned()
            )
        );
        // the copies commit through the port
        let port = FakeGit::flow(vec![]);
        let sync = sync(&port);
        assert_eq!(
            CommitSaves::commit_and_push(&sync, &dir(), Game, "").status,
            GitStatus::Pushed
        );
    }

    #[tag(unit)]
    #[test]
    fn the_message_replaces_the_date_the_time_and_the_trigger() {
        // 2026-12-07 22:05:09, read at UTC
        let when = DateTime::of(T0 + 3_600_000);
        assert_eq!(
            message(" Copie {trigger} du {date} à {time} ", when, Daily, En),
            "Copie Daily du 07/12/2026 à 22:05:09"
        );
        assert_eq!(
            message("{trigger} {trigger}", when, Daily, Fr),
            "Quotidienne Quotidienne"
        );
        assert_eq!(
            message("  ", when, Manual, Fr),
            "Sauvegarde D2R du 07/12/2026 à 22:05:09 (Manuelle)"
        );
        // the Unicode whitespace is trimmed, a control character is kept
        assert_eq!(message("\u{A0}{trigger}\u{3000}", when, Daily, En), "Daily");
        assert_eq!(
            message("\u{202F}", when, Manual, Fr),
            "Sauvegarde D2R du 07/12/2026 à 22:05:09 (Manuelle)"
        );
        assert_eq!(message("{trigger}\u{1}", when, Daily, En), "Daily\u{1}");
        // the default message of each language
        assert_eq!(
            message("", when, Manual, En),
            "D2R backup of 07/12/2026 at 22:05:09 (Manual)"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_labels_of_the_triggers_follow_the_language_of_the_interface() {
        let triggers = [Startup, GameStart, Game, GameStop, Daily, Manual];
        assert_eq!(
            triggers.map(|trigger| message("{trigger}", DateTime::of(0), trigger, En)),
            [
                "Startup",
                "Game launched",
                "During the game",
                "Game closed",
                "Daily",
                "Manual"
            ]
        );
        assert_eq!(
            triggers.map(|trigger| message("{trigger}", DateTime::of(0), trigger, Fr)),
            [
                "Démarrage",
                "Jeu lancé",
                "Pendant le jeu",
                "Jeu fermé",
                "Quotidienne",
                "Manuelle"
            ]
        );
    }

    #[tag(unit)]
    #[test]
    fn the_paths_of_the_ssh_command_use_slashes_between_apostrophes() {
        assert_eq!(
            ssh_command(
                Path::new("C:\\Users\\Moi\\.ssh\\id_ed25519"),
                Path::new("C:\\ProgramData\\D2RSaveManager\\known_hosts")
            ),
            "ssh -i 'C:/Users/Moi/.ssh/id_ed25519' -o IdentitiesOnly=yes -o BatchMode=yes \
             -o StrictHostKeyChecking=accept-new \
             -o UserKnownHostsFile='C:/ProgramData/D2RSaveManager/known_hosts'"
        );
        assert_eq!(
            ssh_command(Path::new("C:\\clé d'accès"), Path::new("kh")),
            "ssh -i 'C:/clé d'\\''accès' -o IdentitiesOnly=yes -o BatchMode=yes \
             -o StrictHostKeyChecking=accept-new -o UserKnownHostsFile='kh'"
        );
    }

    #[tag(unit)]
    #[test]
    fn the_names_of_the_outcomes_are_in_screaming_snake_case() {
        let names = [
            GitStatus::Nothing,
            GitStatus::Committed,
            GitStatus::Pushed,
            GitStatus::Error,
        ]
        .map(GitStatus::name);
        assert_eq!(names, ["NOTHING", "COMMITTED", "PUSHED", "ERROR"]);
    }

    #[tag(unit)]
    #[test]
    fn an_outcome_is_written_in_json_as_its_name_and_read_back() {
        for status in [
            GitStatus::Nothing,
            GitStatus::Committed,
            GitStatus::Pushed,
            GitStatus::Error,
        ] {
            let json = serde_json::to_string(&status).expect("written");
            assert_eq!(json, format!("\"{}\"", status.name()));
            assert_eq!(
                serde_json::from_str::<GitStatus>(&json).expect("read"),
                status
            );
        }
    }
}
