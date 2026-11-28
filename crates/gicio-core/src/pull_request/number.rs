use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::fmt;

/// The number of a pull or merge request within its project (`#12`, `!12`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u64", into = "u64")]
pub struct PullNumber(u64);

impl PullNumber {
    pub fn new(n: u64) -> Result<Self> {
        if n == 0 {
            bail!("a pull request number starts at 1");
        }
        Ok(Self(n))
    }

    pub fn parse(raw: &str) -> Result<Self> {
        Self::new(raw.parse().with_context(|| format!("not a pull request number: {raw:?}"))?)
    }

    pub fn get(self) -> u64 {
        self.0
    }
}

impl TryFrom<u64> for PullNumber {
    type Error = anyhow::Error;
    fn try_from(n: u64) -> Result<Self> {
        Self::new(n)
    }
}

impl From<PullNumber> for u64 {
    fn from(n: PullNumber) -> u64 {
        n.0
    }
}

impl fmt::Display for PullNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_positive_numbers_only() {
        assert_eq!(PullNumber::parse("42").unwrap().get(), 42);
        assert!(PullNumber::parse("0").is_err());
        assert!(PullNumber::parse("-1").is_err());
        assert!(PullNumber::parse("12a").is_err());
    }
}
