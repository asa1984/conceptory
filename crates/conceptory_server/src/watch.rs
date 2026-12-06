//! Watches the OKF bundle roots and reloads on changes.
//!
//! Editors save files in different ways, so the kinds of events that arrive vary too. Instead of
//! dispatching on the event kind, this reloads the whole OKF bundle after receiving a batch of
//! changes within a short interval, and [`State::reload`] determines the display differences by
//! per-document hashes.

use std::{path::PathBuf, sync::Arc, time::Duration};

use notify_debouncer_full::{
    DebounceEventResult, Debouncer, RecommendedCache, new_debouncer,
    notify::{self, RecommendedWatcher, RecursiveMode},
};
use tokio::sync::mpsc;

use crate::snapshot::State;

/// Interval over which changes are batched
const DEBOUNCE: Duration = Duration::from_millis(200);

/// Starts watching. Dropping the return value stops watching.
///
/// # Errors
///
/// Returns an error if a root cannot be watched.
pub fn start(
    roots: &[PathBuf],
    state: Arc<State>,
) -> Result<Debouncer<RecommendedWatcher, RecommendedCache>, notify::Error> {
    let (sender, mut receiver) = mpsc::unbounded_channel::<()>();
    let mut debouncer = new_debouncer(DEBOUNCE, None, move |result: DebounceEventResult| {
        if result.is_ok_and(|events| !events.is_empty()) {
            // The receiver only stops when the server shuts down, so a failed send is fine
            let _ = sender.send(());
        }
    })?;
    for root in roots {
        debouncer.watch(root, RecursiveMode::Recursive)?;
    }

    tokio::spawn(async move {
        while receiver.recv().await.is_some() {
            // Collapse notifications that arrived during a reload into the next single reload
            while receiver.try_recv().is_ok() {}
            let state = Arc::clone(&state);
            // Keep watching even if a reload panics
            let _ = tokio::task::spawn_blocking(move || state.reload()).await;
        }
    });
    Ok(debouncer)
}

// renovate-automerge: notify-debouncer-full
// The test runs the whole path from a change on disk to the reload, which is all that the server
// uses the crate for.
#[cfg(test)]
#[allow(
    clippy::missing_panics_doc,
    reason = "tests report failures by panicking"
)]
mod tests {
    use tokio::time::{Instant, timeout};

    use super::*;
    use crate::{
        snapshot::Event,
        testing::{bundle, write_a},
    };

    #[tokio::test]
    async fn reloads_after_a_file_changes() {
        let root = bundle("watch");
        let state = Arc::new(State::new(vec![root.clone()]).expect("can load the bundle"));
        let mut events = state.subscribe();
        let _watcher = start(std::slice::from_ref(&root), Arc::clone(&state)).expect("can watch");

        // A watcher may miss changes made right after it starts, so keep changing the file until
        // a reload is reported.
        let deadline = Instant::now() + Duration::from_secs(20);
        let mut attempt = 0;
        let event = loop {
            assert!(Instant::now() < deadline, "no reload was reported");
            attempt += 1;
            write_a(&root, &format!("\nAttempt {attempt}.\n"));
            if let Ok(received) = timeout(Duration::from_secs(2), events.recv()).await {
                break received.expect("the state is alive");
            }
        };
        assert!(
            matches!(&event, Event::Changed { changed, .. } if changed == &[root.join("a.md").display().to_string()]),
            "{event:?}"
        );
        assert!(state.snapshot().revision >= 1);
    }
}
