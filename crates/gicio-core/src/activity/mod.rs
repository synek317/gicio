//! A journal of the programs gicio runs in the background (AI CLIs, `gh`/`glab`, git talking to a
//! server, cargo, dotnet…), so the app can show what it is waiting for when something takes long.

mod command_line;
mod entry;
mod event;
mod failure;
mod handle;
mod journal;
mod kind;
mod lines;
mod ran;
mod run;
mod streamed;

pub use command_line::CommandLine;
pub use entry::{ActivityEntry, ActivityId, Outcome, UnixMillis};
pub use event::ActivityEvent;
pub use failure::ProcessFailure;
pub use handle::Activity;
pub use journal::{clear, entries, subscribe};
pub use kind::ActivityKind;
pub use ran::Ran;
pub use streamed::output_streamed;
pub use run::{output_async, output_sync, output_sync_if_slow, run_sync, run_sync_if_slow};
