//! Fetching a request's commits and finding where it branched off its target branch.

use super::local_clone::LocalClone;
use super::PullRequestUrl;
use crate::domain::{CommitId, GitRef, RepoRoot};
use crate::git;
use anyhow::{bail, Context, Result};
use std::collections::HashMap;

/// The commits a review of the request compares.
pub struct Fetched {
    /// The request's latest commit.
    pub head: CommitId,
    /// Where it branched off its target branch: what the forge itself shows the diff against.
    pub base: CommitId,
}

/// `target` is the request's target branch when the forge's CLI told it. Otherwise it is what the
/// forge's trial merge was made on (open requests that can be merged), else the default branch.
pub fn fetch(clone: &LocalClone, pr: &PullRequestUrl, target: Option<&GitRef>) -> Result<Fetched> {
    let (root, remote) = (&clone.root, clone.remote.as_str());
    let head_ref = pr.forge().head_ref(pr.number());
    let merge_ref = pr.forge().merge_ref(pr.number());
    let target_ref = target.map(|b| format!("refs/heads/{b}"));
    let mut wanted = vec![head_ref.clone(), merge_ref.clone(), "HEAD".to_string()];
    wanted.extend(target_ref.clone());
    let listed = ls_remote(root, remote, &wanted)?;
    let Some(head) = listed.get(&head_ref) else {
        bail!("{} is not on {} ({remote}): check the URL", pr.label(), pr.project_url());
    };
    let (tip_ref, via_merge) = match target_ref {
        Some(t) if listed.contains_key(&t) => (t, false),
        _ if listed.contains_key(&merge_ref) => (merge_ref, true),
        _ => ("HEAD".to_string(), false),
    };
    git::git_network(root.path(), &["fetch", "-q", "--no-tags", remote, &head_ref, &tip_ref]).with_context(|| format!("cannot fetch {}", pr.label()))?;
    let tip = listed.get(&tip_ref).context("the target branch is gone")?;
    let tip = if via_merge { git::resolve_commit(root, &GitRef::new(&format!("{}^1", tip.as_str()))?)? } else { tip.clone() };
    let base = CommitId::new(&git::git_str(root.path(), &["merge-base", tip.as_str(), head.as_str()]).context("the request has no commit in common with its target branch")?)?;
    if &base == head {
        bail!("Nothing to review: every commit of {} is already in its target branch.", pr.label());
    }
    Ok(Fetched { head: head.clone(), base })
}

/// Commits of the `wanted` refs that the remote has.
fn ls_remote(root: &RepoRoot, remote: &str, wanted: &[String]) -> Result<HashMap<String, CommitId>> {
    let mut args = vec!["ls-remote", remote];
    args.extend(wanted.iter().map(String::as_str));
    let out = git::git_network(root.path(), &args).with_context(|| format!("cannot reach {remote}"))?;
    Ok(parse_ls_remote(&String::from_utf8_lossy(&out), wanted))
}

fn parse_ls_remote(out: &str, wanted: &[String]) -> HashMap<String, CommitId> {
    out.lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(_, name)| wanted.iter().any(|w| w == name))
        .filter_map(|(sha, name)| Some((name.to_string(), CommitId::new(sha).ok()?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_the_exact_refs_asked_for() {
        let a = "a".repeat(40);
        let b = "b".repeat(40);
        let out = format!("{a}\tHEAD\n{b}\trefs/remotes/origin/HEAD\n{b}\trefs/pull/1/head\n{a}\trefs/pull/11/head\n");
        let got = parse_ls_remote(&out, &["HEAD".into(), "refs/pull/1/head".into()]);
        assert_eq!(got.len(), 2);
        assert_eq!(got["HEAD"].as_str(), a);
        assert_eq!(got["refs/pull/1/head"].as_str(), b);
    }
}
