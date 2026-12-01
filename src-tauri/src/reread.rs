//! Re-reading the working tree without making everyone else wait for git.

use crate::command_error::CommandError;
use crate::publish::err;
use crate::state::{AppState, SessionGuard};
use gicio_core::review::RefreshReport;

/// Re-reads the diff holding the review only to note what to read and to install it: the slow git
/// half runs without it. When the review changed meanwhile, reads again holding it throughout, so a
/// diff older than the review's is never installed. Blocking: call it off the main thread.
pub fn reread_diff(state: &AppState) -> Result<(SessionGuard<'_>, RefreshReport), CommandError> {
    let reread = state.session()?.reread();
    let files = reread.load().map_err(err)?;
    let mut s = state.session()?;
    let report = match s.install_reread(&reread, files).map_err(err)? {
        Some(report) => report,
        None => s.refresh(None).map_err(err)?,
    };
    Ok((s, report))
}
