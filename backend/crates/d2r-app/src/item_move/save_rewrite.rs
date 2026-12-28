//! Rewrite of one or two save files, all or nothing. Each file is first copied next to itself
//! as `<file name>.bak` (only the last safety copy is kept), its new content is written to
//! `<file name>.tmp` in the same folder, and only once every safety copy and every temporary
//! file is written are the temporary files renamed over the saves. A failure before the first
//! rename changes no save and removes the temporary files; a failed rename puts the files
//! already rewritten back, so that an item is neither lost nor doubled.

use std::fmt;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::save_store::{SaveRewriter, SaveStoreError};

/// A save file to rewrite and its new content.
#[derive(Clone, Debug, PartialEq)]
pub struct FileRewrite {
    /// The save file (`.d2s` or `.d2i`).
    pub file: PathBuf,
    /// Its new content.
    pub content: Vec<u8>,
}

/// Step of the rewrite of a file; its `Display` is the action, for the logs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewriteStep {
    /// Copy of the file to its safety copy.
    SafetyCopy,
    /// Writing of the new content to the temporary file.
    TemporaryWrite,
    /// Rename of the temporary file over the file.
    Replace,
}

impl fmt::Display for RewriteStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RewriteStep::SafetyCopy => "make the safety copy of",
            RewriteStep::TemporaryWrite => "write the temporary file of",
            RewriteStep::Replace => "replace",
        })
    }
}

/// A rewritten file that could not be put back: its original is in its safety copy.
#[derive(Debug, PartialEq)]
pub struct NotRestored {
    /// The save file, left with its new content.
    pub file: PathBuf,
    /// Its safety copy, which holds its original content.
    pub safety_copy: PathBuf,
    /// Why it could not be put back.
    pub reason: SaveStoreError,
}

impl fmt::Display for NotRestored {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} keeps its new content, its original is in {} ({})",
            self.file.display(),
            self.safety_copy.display(),
            self.reason
        )
    }
}

/// Why a rewrite failed. Its `Display` is an English text for the logs, which does not repeat
/// the wrapped error given by `source()`.
#[derive(Debug, PartialEq, Error)]
pub enum RewriteError {
    /// A step failed on a file; no save is changed (the files already rewritten were put
    /// back).
    #[error("cannot {step} {}; no save was changed", file.display())]
    Failed {
        /// The step that failed.
        step: RewriteStep,
        /// The save file it concerned.
        file: PathBuf,
        /// The error of the store.
        #[source]
        cause: SaveStoreError,
    },
    /// The rename of a file failed, and putting back the files already rewritten failed too.
    #[error(
        "cannot replace {}, and the files already rewritten could not all be put back: {}",
        file.display(),
        listed(not_restored)
    )]
    RollbackFailed {
        /// The save file whose rename failed.
        file: PathBuf,
        /// The error of the store.
        #[source]
        cause: SaveStoreError,
        /// The files left with their new content.
        not_restored: Vec<NotRestored>,
    },
}

/// The files of `not_restored`, separated by semicolons.
fn listed(not_restored: &[NotRestored]) -> String {
    let texts: Vec<String> = not_restored.iter().map(ToString::to_string).collect();
    texts.join("; ")
}

/// Rewrites every file of `rewrites` with its new content through `rewriter`, all or nothing.
pub fn rewrite_saves<R: SaveRewriter + ?Sized>(
    rewriter: &R,
    rewrites: &[FileRewrite],
) -> Result<(), RewriteError> {
    for (index, rewrite) in rewrites.iter().enumerate() {
        if let Err((step, cause)) = prepare(rewriter, rewrite) {
            remove_temporaries(rewriter, &rewrites[..index]);
            return Err(RewriteError::Failed {
                step,
                file: rewrite.file.clone(),
                cause,
            });
        }
    }
    for (index, rewrite) in rewrites.iter().enumerate() {
        if let Err(cause) = rewriter.replace_file(&temporary(&rewrite.file), &rewrite.file) {
            remove_temporaries(rewriter, &rewrites[index..]);
            let not_restored = put_back(rewriter, &rewrites[..index]);
            let file = rewrite.file.clone();
            return Err(if not_restored.is_empty() {
                RewriteError::Failed {
                    step: RewriteStep::Replace,
                    file,
                    cause,
                }
            } else {
                RewriteError::RollbackFailed {
                    file,
                    cause,
                    not_restored,
                }
            });
        }
    }
    Ok(())
}

/// Writes the safety copy and the temporary file of `rewrite`.
fn prepare<R: SaveRewriter + ?Sized>(
    rewriter: &R,
    rewrite: &FileRewrite,
) -> Result<(), (RewriteStep, SaveStoreError)> {
    rewriter
        .copy_file(&rewrite.file, &safety_copy(&rewrite.file))
        .map_err(|cause| (RewriteStep::SafetyCopy, cause))?;
    rewriter
        .write_file(&temporary(&rewrite.file), &rewrite.content)
        .map_err(|cause| (RewriteStep::TemporaryWrite, cause))
}

/// Deletes the temporary files of `rewrites`; a failure is ignored, as a temporary file left
/// behind is overwritten by the next attempt.
fn remove_temporaries<R: SaveRewriter + ?Sized>(rewriter: &R, rewrites: &[FileRewrite]) {
    for rewrite in rewrites {
        let _ = rewriter.delete_file(&temporary(&rewrite.file));
    }
}

/// Puts the files of `rewritten` back from their safety copies, through their temporary
/// files; returns those that could not be.
fn put_back<R: SaveRewriter + ?Sized>(rewriter: &R, rewritten: &[FileRewrite]) -> Vec<NotRestored> {
    rewritten
        .iter()
        .filter_map(|rewrite| {
            let safety_copy = safety_copy(&rewrite.file);
            let temporary = temporary(&rewrite.file);
            rewriter
                .copy_file(&safety_copy, &temporary)
                .and_then(|()| rewriter.replace_file(&temporary, &rewrite.file))
                .err()
                .map(|reason| NotRestored {
                    file: rewrite.file.clone(),
                    safety_copy,
                    reason,
                })
        })
        .collect()
}

/// `file` followed by `suffix`, in the same folder.
fn with_suffix(file: &Path, suffix: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// The safety copy of `file`: `<file name>.bak`, next to it.
fn safety_copy(file: &Path) -> PathBuf {
    with_suffix(file, ".bak")
}

/// The temporary file of `file`: `<file name>.tmp`, next to it.
fn temporary(file: &Path) -> PathBuf {
    with_suffix(file, ".tmp")
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use d2r_test_tag::tag;

    use super::{FileRewrite, NotRestored, RewriteError, RewriteStep, rewrite_saves};
    use crate::save_store::SaveStoreError;
    use crate::testing::save_rewriter::{FakeRewriter, Operation};

    const AZULA: &str = "saves/Azula.d2s";
    const STASH: &str = "saves/SharedStashSoftCoreV2.d2i";

    fn rewrite(file: &str, content: &str) -> FileRewrite {
        FileRewrite {
            file: PathBuf::from(file),
            content: content.as_bytes().to_vec(),
        }
    }

    fn files(entries: &[(&str, &str)]) -> BTreeMap<PathBuf, String> {
        entries
            .iter()
            .map(|(path, content)| (PathBuf::from(path), (*content).to_owned()))
            .collect()
    }

    fn refused(path: &str) -> SaveStoreError {
        SaveStoreError::Unwritable {
            path: PathBuf::from(path),
            reason: "refused".to_owned(),
        }
    }

    /// A character and the shared stash, before a move.
    fn two_saves() -> FakeRewriter {
        FakeRewriter::default()
            .with_file(AZULA, "azula before")
            .with_file(STASH, "stash before")
    }

    fn both_rewritten() -> [FileRewrite; 2] {
        [rewrite(AZULA, "azula after"), rewrite(STASH, "stash after")]
    }

    /// The two saves untouched, with their safety copies, and no temporary file left.
    fn unchanged_with_safety_copies() -> BTreeMap<PathBuf, String> {
        files(&[
            (AZULA, "azula before"),
            ("saves/Azula.d2s.bak", "azula before"),
            (STASH, "stash before"),
            ("saves/SharedStashSoftCoreV2.d2i.bak", "stash before"),
        ])
    }

    #[tag(unit)]
    #[test]
    fn both_files_get_their_new_content_after_a_safety_copy_of_their_original() {
        let rewriter = two_saves();
        assert_eq!(rewrite_saves(&rewriter, &both_rewritten()), Ok(()));
        assert_eq!(
            rewriter.contents(),
            files(&[
                (AZULA, "azula after"),
                ("saves/Azula.d2s.bak", "azula before"),
                (STASH, "stash after"),
                ("saves/SharedStashSoftCoreV2.d2i.bak", "stash before"),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn only_the_last_safety_copy_is_kept() {
        let rewriter = FakeRewriter::default()
            .with_file(AZULA, "azula before")
            .with_file("saves/Azula.d2s.bak", "azula long ago");
        assert_eq!(
            rewrite_saves(&rewriter, &[rewrite(AZULA, "azula after")]),
            Ok(())
        );
        assert_eq!(
            rewriter.contents(),
            files(&[
                (AZULA, "azula after"),
                ("saves/Azula.d2s.bak", "azula before"),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_temporary_file_left_by_a_previous_attempt_does_not_prevent_the_rewrite() {
        let rewriter = FakeRewriter::default()
            .with_file(AZULA, "azula before")
            .with_file("saves/Azula.d2s.tmp", "half written");
        assert_eq!(
            rewrite_saves(&rewriter, &[rewrite(AZULA, "azula after")]),
            Ok(())
        );
        assert_eq!(
            rewriter.contents(),
            files(&[
                (AZULA, "azula after"),
                ("saves/Azula.d2s.bak", "azula before"),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_safety_copy_changes_no_save_and_removes_the_temporary_files() {
        let rewriter = two_saves().refusing(Operation::Copy, "saves/SharedStashSoftCoreV2.d2i.bak");
        assert_eq!(
            rewrite_saves(&rewriter, &both_rewritten()),
            Err(RewriteError::Failed {
                step: RewriteStep::SafetyCopy,
                file: PathBuf::from(STASH),
                cause: refused("saves/SharedStashSoftCoreV2.d2i.bak"),
            })
        );
        assert_eq!(
            rewriter.contents(),
            files(&[
                (AZULA, "azula before"),
                ("saves/Azula.d2s.bak", "azula before"),
                (STASH, "stash before"),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn a_failed_temporary_write_changes_no_save_and_removes_the_temporary_files() {
        let rewriter =
            two_saves().refusing(Operation::Write, "saves/SharedStashSoftCoreV2.d2i.tmp");
        assert_eq!(
            rewrite_saves(&rewriter, &both_rewritten()),
            Err(RewriteError::Failed {
                step: RewriteStep::TemporaryWrite,
                file: PathBuf::from(STASH),
                cause: refused("saves/SharedStashSoftCoreV2.d2i.tmp"),
            })
        );
        assert_eq!(rewriter.contents(), unchanged_with_safety_copies());
    }

    #[tag(unit)]
    #[test]
    fn a_temporary_file_that_cannot_be_removed_is_left_for_the_next_attempt() {
        let rewriter = two_saves()
            .refusing(Operation::Replace, AZULA)
            .refusing(Operation::Delete, "saves/Azula.d2s.tmp");
        assert_eq!(
            rewrite_saves(&rewriter, &both_rewritten()),
            Err(RewriteError::Failed {
                step: RewriteStep::Replace,
                file: PathBuf::from(AZULA),
                cause: refused(AZULA),
            })
        );
        let mut expected = unchanged_with_safety_copies();
        expected.insert(
            PathBuf::from("saves/Azula.d2s.tmp"),
            "azula after".to_owned(),
        );
        assert_eq!(rewriter.contents(), expected);
    }

    #[tag(unit)]
    #[test]
    fn a_failed_first_rename_changes_no_save_and_removes_the_temporary_files() {
        let rewriter = two_saves().refusing(Operation::Replace, AZULA);
        assert_eq!(
            rewrite_saves(&rewriter, &both_rewritten()),
            Err(RewriteError::Failed {
                step: RewriteStep::Replace,
                file: PathBuf::from(AZULA),
                cause: refused(AZULA),
            })
        );
        assert_eq!(rewriter.contents(), unchanged_with_safety_copies());
    }

    #[tag(unit)]
    #[test]
    fn a_failed_second_rename_puts_the_first_file_back() {
        let rewriter = two_saves().refusing(Operation::Replace, STASH);
        assert_eq!(
            rewrite_saves(&rewriter, &both_rewritten()),
            Err(RewriteError::Failed {
                step: RewriteStep::Replace,
                file: PathBuf::from(STASH),
                cause: refused(STASH),
            })
        );
        assert_eq!(rewriter.contents(), unchanged_with_safety_copies());
    }

    #[tag(unit)]
    #[test]
    fn a_failed_put_back_names_the_safety_copy_that_holds_the_original() {
        // the first file is put back from its safety copy, through its temporary file
        let rewriter = two_saves()
            .refusing(Operation::Replace, STASH)
            .refusing(Operation::Copy, "saves/Azula.d2s.tmp");
        assert_eq!(
            rewrite_saves(&rewriter, &both_rewritten()),
            Err(RewriteError::RollbackFailed {
                file: PathBuf::from(STASH),
                cause: refused(STASH),
                not_restored: vec![NotRestored {
                    file: PathBuf::from(AZULA),
                    safety_copy: PathBuf::from("saves/Azula.d2s.bak"),
                    reason: refused("saves/Azula.d2s.tmp"),
                }],
            })
        );
        assert_eq!(
            rewriter.contents(),
            files(&[
                (AZULA, "azula after"),
                ("saves/Azula.d2s.bak", "azula before"),
                (STASH, "stash before"),
                ("saves/SharedStashSoftCoreV2.d2i.bak", "stash before"),
            ])
        );
    }

    #[tag(unit)]
    #[test]
    fn every_error_has_an_english_text_for_the_logs() {
        let failed = |step| RewriteError::Failed {
            step,
            file: PathBuf::from(STASH),
            cause: refused("saves/SharedStashSoftCoreV2.d2i.tmp"),
        };
        let not_restored = |file: &str| NotRestored {
            file: PathBuf::from(file),
            safety_copy: PathBuf::from(format!("{file}.bak")),
            reason: refused(&format!("{file}.tmp")),
        };
        let texts = [
            (
                failed(RewriteStep::SafetyCopy),
                "cannot make the safety copy of saves/SharedStashSoftCoreV2.d2i; \
                 no save was changed",
            ),
            (
                failed(RewriteStep::TemporaryWrite),
                "cannot write the temporary file of saves/SharedStashSoftCoreV2.d2i; \
                 no save was changed",
            ),
            (
                failed(RewriteStep::Replace),
                "cannot replace saves/SharedStashSoftCoreV2.d2i; no save was changed",
            ),
            (
                RewriteError::RollbackFailed {
                    file: PathBuf::from(STASH),
                    cause: refused(STASH),
                    not_restored: vec![not_restored(AZULA), not_restored("saves/Mule.d2s")],
                },
                "cannot replace saves/SharedStashSoftCoreV2.d2i, and the files already \
                 rewritten could not all be put back: saves/Azula.d2s keeps its new content, \
                 its original is in saves/Azula.d2s.bak (cannot write saves/Azula.d2s.tmp: \
                 refused); saves/Mule.d2s keeps its new content, its original is in \
                 saves/Mule.d2s.bak (cannot write saves/Mule.d2s.tmp: refused)",
            ),
        ];
        for (error, text) in texts {
            assert_eq!(error.to_string(), text);
            let source = std::error::Error::source(&error).expect("source");
            assert!(source.to_string().ends_with(": refused"));
        }
    }
}
