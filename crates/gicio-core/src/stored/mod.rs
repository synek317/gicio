//! What gicio keeps on disk between reviews, for the Sessions view: reviews of requests with their
//! review copies (in `~/.gicio`, and where versions before kept them), gicio's own clones, and the
//! reviews of repositories' own changes. Listed with their size and any work that would be lost,
//! and deleted on request: only what gicio made, never the reviewer's own checkouts. Also the
//! reviews kept for the one about to be started, to continue one of them or start anew.

mod delete;
mod disk_size;
mod found;
mod item;
mod kept;
mod list;
mod project;
mod removal;
mod request_key;
mod roots;
mod scan_home;
mod scan_legacy;
mod scan_repos;
mod summary;
mod unsaved;

pub use delete::{delete, Deleted, NotDeleted, Request};
pub use item::{ItemId, ItemKind, Location, StoredItem};
pub use kept::{continue_kept, discard, kept, KeptName, KeptReview};
pub use list::{list, OpenReview};
pub use project::CurrentProject;
pub use roots::StorageRoots;
pub use summary::ReviewProgress;
pub use unsaved::Unsaved;
