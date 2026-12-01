use std::fmt;

/// An AI call that did not finish on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interrupted {
    Stopped,
    TimedOut,
}

impl Interrupted {
    pub fn of(e: &anyhow::Error) -> Option<Self> {
        e.downcast_ref::<Self>().copied()
    }
}

impl fmt::Display for Interrupted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Interrupted::Stopped => "stopped by you",
            Interrupted::TimedOut => "AI call timed out",
        })
    }
}

impl std::error::Error for Interrupted {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_recognised_through_context() {
        let e = anyhow::Error::new(Interrupted::Stopped).context("claude failed");
        assert_eq!(Interrupted::of(&e), Some(Interrupted::Stopped));
        assert_eq!(Interrupted::of(&anyhow::anyhow!("other")), None);
    }

    #[test]
    fn a_stop_still_reads_as_stopped() {
        assert!(Interrupted::Stopped.to_string().contains("stopped"));
    }
}
