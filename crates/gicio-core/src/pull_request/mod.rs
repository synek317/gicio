//! Reviewing a GitHub pull request or a GitLab merge request from its URL. Its commits are fetched
//! with git (the forges publish them as refs) into a local clone of the project and checked out in
//! a worktree of their own, so the reviewer's own checkout stays as it is. The title, description
//! and target branch come from the `gh` or `glab` CLI when it is installed.

pub mod comments;
mod fetch;
mod forge;
mod host;
mod info;
mod local_clone;
mod metadata;
mod number;
mod prepare;
mod project_path;
mod remote;
mod url;
mod worktree;

pub use forge::Forge;
pub use host::ForgeHost;
pub use info::PullRequestInfo;
pub use number::PullNumber;
pub use prepare::{prepare, PreparedPullRequest, PullRequestDirs};
pub use project_path::ProjectPath;
pub use url::PullRequestUrl;
