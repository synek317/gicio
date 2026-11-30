//! Pushing the review copy's commit to a new branch: of the request's own project (through the
//! remote the request was fetched from) or of another project on the same host (same kind of URL
//! as that remote). A branch that is already there is never touched.

use super::super::remote;
use super::super::{ProjectPath, PullRequestUrl};
use super::BranchName;
use crate::domain::RepoRoot;
use crate::git;
use anyhow::{bail, Context, Result};

pub fn push_new_branch(root: &RepoRoot, pr: &PullRequestUrl, project: &ProjectPath, branch: &BranchName) -> Result<()> {
    let remote = remote::find(root, pr).with_context(|| format!("no git remote of {} points at {}", root.path().display(), pr.project_url()))?;
    let destination = if project.same_as(pr.project()) {
        remote.as_str().to_string()
    } else {
        let url = git::git_str(root.path(), &["remote", "get-url", "--push", remote.as_str()])?;
        retarget(&url, project).with_context(|| format!("cannot tell how to reach {project} from {url}"))?
    };
    let target = branch.remote_ref();
    let listed = git::git_network(root.path(), &["ls-remote", &destination, &target]).with_context(|| format!("cannot reach {project}"))?;
    if !listed.is_empty() {
        bail!("{project} already has a branch {branch}: choose another name");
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
    fn pushes_new_branches_only() {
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
        let feature_tip = git(&server, &["rev-parse", "feature"]);

        let pr = PullRequestUrl::parse("https://github.com/o/r/pull/1").unwrap();
        let root = git::toplevel(&work).unwrap();
        git(&work, &["commit", "-q", "--allow-empty", "-m", "review"]);
        let err = push_new_branch(&root, &pr, pr.project(), &BranchName::new("feature").unwrap()).unwrap_err();
        assert!(err.to_string().contains("already has"));
        assert_eq!(git(&server, &["rev-parse", "feature"]), feature_tip, "an existing branch is left alone");

        push_new_branch(&root, &pr, pr.project(), &BranchName::new("review/pr-1").unwrap()).unwrap();
        assert_eq!(git(&server, &["rev-parse", "review/pr-1"]), git(&work, &["rev-parse", "HEAD"]));
        std::fs::remove_dir_all(&base).unwrap();
    }
}
