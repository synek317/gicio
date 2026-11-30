use super::{ActivityEntry, ActivityId};
use serde::Serialize;

/// A change in the journal, for a live view of it.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ActivityEvent {
    /// A run started or ended. Its `output` is left empty: lines come as [`ActivityEvent::Output`].
    Entry { entry: ActivityEntry },
    /// A run printed a line.
    Output { id: ActivityId, line: String },
}
