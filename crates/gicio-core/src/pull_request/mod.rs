//! Reviewing a GitHub pull request or a GitLab merge request from its URL. Its commits are fetched
//! with git (the forges publish them as refs) into a local clone of the project (the one in the
//! current directory when it is one, else gicio's own in `~/.gicio`) and checked out in a worktree
//! of their own in `~/.gicio`, so the reviewer's own checkout stays as it is. The review's progress
//! belongs to the request (host, project and number), not to the directory gicio runs in. The
//! title, description and target branch come from the `gh` or `glab` CLI when it is installed.

pub mod comments;
mod fetch;
mod forge;
mod forge_project;
pub mod hand_back;
mod home;
mod host;
mod info;
mod legacy;
mod local_clone;
mod metadata;
mod number;
mod prepare;
mod progress;
mod project_path;
mod remote;
mod url;
mod request_state;
pub(crate) mod worktree;

pub use forge::Forge;
pub use forge_project::ForgeProject;
pub use home::GicioHome;
pub use host::ForgeHost;
pub use info::PullRequestInfo;
pub use legacy::LegacyDirs;
pub use number::PullNumber;
pub use prepare::{prepare, PreparedPullRequest, PullRequestDirs};
pub use project_path::ProjectPath;
pub use request_state::RequestState;
pub use url::PullRequestUrl;
