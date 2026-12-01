mod chat_job;
mod registry;
mod simple;
mod discussion_job;

pub use registry::{JobId, JobInfo, JobKind, JobStatus, Jobs};
pub use discussion_job::spawn_discussion_job;
pub use chat_job::{spawn_chat_job, ChatRequest};
pub use simple::{run_added_ai_job, run_ai_job, run_command_job, run_tool_job};
