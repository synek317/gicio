use super::PullNumber;
use serde::{Deserialize, Serialize};

/// Where a request lives: GitHub (pull requests) or GitLab (merge requests), hosted or self-hosted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Forge {
    #[serde(rename = "github")]
    GitHub,
    #[serde(rename = "gitlab")]
    GitLab,
}

impl Forge {
    /// The ref under which the forge keeps the request's latest commit.
    pub fn head_ref(self, n: PullNumber) -> String {
        format!("{}/{n}/head", self.ref_prefix())
    }

    /// The ref with a trial merge into the target branch, whose first parent is that branch. The
    /// forge keeps it only while the request is open and can be merged.
    pub fn merge_ref(self, n: PullNumber) -> String {
        format!("{}/{n}/merge", self.ref_prefix())
    }

    fn ref_prefix(self) -> &'static str {
        match self {
            Self::GitHub => "refs/pull",
            Self::GitLab => "refs/merge-requests",
        }
    }

    /// How people refer to request `n`: `PR #12` or `MR !12`.
    pub fn label(self, n: PullNumber) -> String {
        match self {
            Self::GitHub => format!("PR #{n}"),
            Self::GitLab => format!("MR !{n}"),
        }
    }

    /// Short tag for directory names.
    pub fn tag(self) -> &'static str {
        match self {
            Self::GitHub => "pr",
            Self::GitLab => "mr",
        }
    }

    /// The forge's own command line tool, used (when installed) for the title and description.
    pub fn cli(self) -> &'static str {
        match self {
            Self::GitHub => "gh",
            Self::GitLab => "glab",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refs_and_labels() {
        let n = PullNumber::new(7).unwrap();
        assert_eq!(Forge::GitHub.head_ref(n), "refs/pull/7/head");
        assert_eq!(Forge::GitLab.merge_ref(n), "refs/merge-requests/7/merge");
        assert_eq!(Forge::GitHub.label(n), "PR #7");
        assert_eq!(Forge::GitLab.label(n), "MR !7");
    }
}
