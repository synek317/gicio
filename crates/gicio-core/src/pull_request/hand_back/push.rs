//! Pushing the review copy's commit to a branch: of the request's own project (through the remote
//! the request was fetched from) or of a fork (same host, same kind of URL as that remote). Never
//! forced: a branch that moved meanwhile rejects the push.

use super::super::remote;
use super::super::{ProjectPath, PullRequestUrl};
use super::BranchName;
use crate::domain::RepoRoot;
use crate::git;
use anyhow::{bail, Context, Result};

/// Whether the branch must already exist (the request's own) or must not (a new one).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BranchState {
    Existing,
    New,
}

pub fn push(root: &RepoRoot, pr: &PullRequestUrl, project: &ProjectPath, branch: &BranchName, state: BranchState) -> Result<()> {
    let remote = remote::find(root, pr).with_context(|| format!("no git remote of {} points at {}", root.path().display(), pr.project_url()))?;
    let destination = if project.same_as(pr.project()) {
        remote.as_str().to_string()
    } else {
        let url = git::git_str(root.path(), &["remote", "get-url", "--push", remote.as_str()])?;
        retarget(&url, project).with_context(|| format!("cannot tell how to reach {project} from {url}"))?
    };
    let target = branch.remote_ref();
    let listed = git::git_network(root.path(), &["ls-remote", &destination, &target]).with_context(|| format!("cannot reach {project}"))?;
    let exists = !listed.is_empty();
    match state {
        BranchState::New if exists => bail!("{project} already has a branch {branch}: choose another name"),
        BranchState::Existing if !exists => bail!("{project} no longer has the branch {branch}"),
        _ => {}
    }
    git::git_network(root.path(), &["push", "-q", &destination, &format!("HEAD:{target}")]).with_context(|| format!("cannot push to {branch} of {project}"))?;
    Ok(())
}

/// The URL of `project` on the same server, in the form of `url`: `https://host/a/b.git` or
/// `git@host:a/b.git`.
fn retarget(url: &str, project: &ProjectPath) -> Option<String> {
    if let Some((scheme, rest)) = url.split_once("://") {
        let (authority, _) = rest.split_once('/')?;
        return Some(format!("{scheme}://{authority}/{project}.git"));
    }
    let (host, _) = url.split_once(':')?;
    (!host.contains('/')).then(|| format!("{host}:{project}.git"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forks_are_reached_like_the_remote() {
        let fork = ProjectPath::new("someone/repo").unwrap();
        assert_eq!(retarget("https://github.com/owner/repo.git", &fork).unwrap(), "https://github.com/someone/repo.git");
        assert_eq!(retarget("ssh://git@gitlab.example.com:2222/g/p.git", &fork).unwrap(), "ssh://git@gitlab.example.com:2222/someone/repo.git");
        assert_eq!(retarget("git@github.com:owner/repo.git", &fork).unwrap(), "git@github.com:someone/repo.git");
        assert!(retarget("/srv/git/repo", &fork).is_none());
    }

    fn git(dir: &std::path::Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git").current_dir(dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A clone whose `origin` says github.com/o/r, rewritten by git to a local bare repository.
    #[test]
    fn pushes_without_forcing_and_new_branches_must_be_new() {
        let base = std::env::temp_dir().join(format!("gicio-test-push-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (server, work) = (base.join("server.git"), base.join("work"));
        std::fs::create_dir_all(&work).unwrap();
        git(&base, &["init", "-q", "--bare", server.to_str().unwrap()]);
        git(&work, &["init", "-q"]);
        for (k, v) in [("user.email", "t@t"), ("user.name", "t")] {
            git(&work, &["config", k, v]);
        }
        git(&work, &["config", &format!("url.{}.insteadOf", server.display()), "https://github.com/o/r.git"]);
        git(&work, &["remote", "add", "origin", "https://github.com/o/r.git"]);
        git(&work, &["commit", "-q", "--allow-empty", "-m", "pr"]);
        git(&work, &["push", "-q", "origin", "HEAD:refs/heads/feature"]);

        let pr = PullRequestUrl::parse("https://github.com/o/r/pull/1").unwrap();
        let root = git::toplevel(&work).unwrap();
        let project = pr.project().clone();
        let feature = BranchName::new("feature").unwrap();
        git(&work, &["commit", "-q", "--allow-empty", "-m", "review"]);
        push(&root, &pr, &project, &feature, BranchState::Existing).unwrap();
        assert_eq!(git(&server, &["rev-parse", "feature"]), git(&work, &["rev-parse", "HEAD"]));

        assert!(push(&root, &pr, &project, &feature, BranchState::New).unwrap_err().to_string().contains("already has"));
        assert!(push(&root, &pr, &project, &BranchName::new("gone").unwrap(), BranchState::Existing).is_err());

        // Someone else pushed meanwhile: the push is rejected, not forced.
        git(&work, &["reset", "-q", "--hard", "HEAD~1"]);
        git(&work, &["commit", "-q", "--allow-empty", "-m", "diverged"]);
        assert!(push(&root, &pr, &project, &feature, BranchState::Existing).is_err());

        push(&root, &pr, &project, &BranchName::new("review/pr-1").unwrap(), BranchState::New).unwrap();
        assert_eq!(git(&server, &["rev-parse", "review/pr-1"]), git(&work, &["rev-parse", "HEAD"]));
        std::fs::remove_dir_all(&base).unwrap();
    }
}
