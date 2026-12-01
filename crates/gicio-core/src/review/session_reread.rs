//! Re-reading the working tree in two halves, so that whoever shares the session does not wait for
//! git: [`Session::reread`] notes what to read, [`Reread::load`] reads it without the session, and
//! [`Session::install_reread`] puts it in place, unless the review changed in between.

use super::{RefreshReport, Session};
use crate::diff::{load_diff, DiffOptions, FileDiff};
use crate::domain::{CommitId, RepoRoot};
use anyhow::Result;

/// What re-reading the diff needs, as the session was at one moment.
pub struct Reread {
    repo: RepoRoot,
    base: CommitId,
    options: DiffOptions,
    version: u64,
}

impl Reread {
    /// The slow half: the diff of every changed file. Needs no session.
    pub fn load(&self) -> Result<Vec<FileDiff>> {
        load_diff(&self.repo, &self.base, self.options)
    }
}

impl Session {
    pub fn reread(&self) -> Reread {
        Reread { repo: self.state.repo.clone(), base: self.state.base_commit.clone(), options: self.state.diff_options, version: self.version() }
    }

    /// Installs `files`, which `reread` loaded. `None` when the review changed since `reread` was
    /// taken: the diff may be older than what the review shows, so it is left out (re-read again).
    pub fn install_reread(&mut self, reread: &Reread, files: Vec<FileDiff>) -> Result<Option<RefreshReport>> {
        let same = reread.version == self.version() && reread.repo == self.state.repo && reread.base == self.state.base_commit && reread.options == self.state.diff_options;
        if !same {
            return Ok(None);
        }
        self.install_diff(files, None).map(Some)
    }
}

#[cfg(test)]
mod tests {
    use crate::ai::AiBackend;
    use crate::domain::{FilePath, GitRef};
    use crate::review::Session;
    use crate::stage::StageMode;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    /// A throwaway repository with `a.rs` committed and one line of the reviewed change on top.
    fn repo(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gicio-test-reread-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let git = |args: &[&str]| assert!(Command::new("git").current_dir(&dir).args(args).output().unwrap().status.success());
        git(&["init", "-q"]);
        git(&["config", "user.email", "t@t"]);
        git(&["config", "user.name", "t"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\n").unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "base"]);
        std::fs::write(dir.join("a.rs"), "fn a() {}\nfn reviewed() {}\n").unwrap();
        dir
    }

    fn open(dir: &Path) -> Session {
        Session::open(dir, GitRef::new("HEAD").unwrap(), AiBackend::default(), StageMode::Memory).unwrap()
    }

    #[test]
    fn installs_what_was_read_while_the_review_stood_still() {
        let dir = repo("still");
        let mut s = open(&dir);
        std::fs::write(dir.join("b.rs"), "fn b() {}\n").unwrap();
        let reread = s.reread();
        let files = reread.load().unwrap();
        let report = s.install_reread(&reread, files).unwrap().expect("installed");
        assert_eq!(report.touched_files.iter().map(|f| f.to_string()).collect::<Vec<_>>(), ["b.rs"]);
        assert!(s.file(&FilePath::new("b.rs").unwrap()).is_some());
    }

    #[test]
    fn leaves_out_what_was_read_before_the_review_changed() {
        let dir = repo("changed");
        let mut s = open(&dir);
        std::fs::write(dir.join("b.rs"), "fn b() {}\n").unwrap();
        let reread = s.reread();
        let files = reread.load().unwrap();
        s.touch();
        assert!(s.install_reread(&reread, files).unwrap().is_none());
        assert!(s.file(&FilePath::new("b.rs").unwrap()).is_none());
    }
}
