use super::{Finding, FindingId};
use serde::{Deserialize, Serialize};

/// What makes two findings the same problem across runs of the tool that reported them: who reported
/// it, where (the file and the code, not the line number, which moves) and what it says. Running a
/// command again gives its findings new ids; this finds their discussions again.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FindingKey(String);

impl FindingKey {
    pub fn of(f: &Finding) -> Self {
        let command = f.command.as_ref().map(|c| c.to_string()).unwrap_or_default();
        Self([format!("{:?}", f.source), command, f.path.to_string(), format!("{:?}", f.side), f.title.trim().to_string(), f.code.trim().to_string()].join("\u{1f}"))
    }
}

/// The finding a discussion was started for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FindingLink {
    pub id: FindingId,
    pub key: FindingKey,
}

impl FindingLink {
    pub fn of(f: &Finding) -> Self {
        Self { id: f.id.clone(), key: FindingKey::of(f) }
    }
}
