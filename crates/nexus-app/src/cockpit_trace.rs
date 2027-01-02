//! Optional, local, Debug-only flight evidence. No file IO or waiting on the UI or watcher.
use crate::core::cockpit::Source;
use crossbeam_channel::{Sender, bounded};
use nexus_journal::Timestamp;
use std::io::{self, Write};
use std::sync::OnceLock;

const LIMIT: usize = 4 * 1024 * 1024;
static QUEUE: OnceLock<Sender<String>> = OnceLock::new();

pub fn start(dir: &std::path::Path) -> io::Result<()> {
    let file = std::fs::File::create_new(dir.join("cockpit.log"))?;
    let (tx, rx) = bounded::<String>(128);
    std::thread::Builder::new()
        .name("cockpit-log".into())
        .spawn(move || {
            if write_trace(file, rx, LIMIT).is_err() {
                tracing::warn!("Cockpit diagnostics stopped after a write failure");
            }
        })?;
    QUEUE
        .set(tx)
        .map_err(|_| io::Error::other("Trace already active"))?;
    record(|| format!("start fixture={}", crate::launch::isolated()));
    Ok(())
}

fn write_trace(
    mut file: impl Write,
    rows: impl IntoIterator<Item = String>,
    mut remaining: usize,
) -> io::Result<()> {
    const END: &str = "Trace limit reached\n";
    for line in rows {
        if line.len() + END.len() > remaining {
            if remaining >= END.len() {
                file.write_all(END.as_bytes())?;
            }
            break;
        }
        remaining -= line.len();
        file.write_all(line.as_bytes())?;
    }
    Ok(())
}

// Only numeric telemetry, enums and constant descriptions. Never send journal text, paths or IDs.
pub fn record(message: impl FnOnce() -> String) {
    if !crate::launch::tracing_cockpit() {
        return;
    }
    if let Some(tx) = QUEUE.get().filter(|tx| !tx.is_full()) {
        let ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let _ = tx.try_send(format!("{ms} {}\n", message()));
    }
}

pub fn status(
    st: &nexus_journal::companion::Status,
    feed: crate::core::SnapshotStatus,
    now: Timestamp,
    accepted: bool,
    reason: &'static str,
    has_sample: bool,
    journal_ts: Timestamp,
) {
    use crate::core::SnapshotStatus;
    if !crate::launch::tracing_cockpit() {
        return;
    }
    // Repeated identical reports are useful as cadence evidence, but not at poll frequency.

    let key = (
        feed,
        accepted,
        reason,
        st.flags,
        st.flags2,
        st.flags2_reported,
        st.pips,
        st.fire_group,
    );
    type Signature = (
        SnapshotStatus,
        bool,
        &'static str,
        u32,
        u32,
        bool,
        Option<[u8; 3]>,
        Option<u32>,
    );
    thread_local! {
        static LAST: std::cell::Cell<Option<(Signature, Timestamp)>> = const { std::cell::Cell::new(None) };
    }
    if LAST
        .get()
        .is_some_and(|(prior, time)| key == prior && now.0.saturating_sub(time.0) < 10)
    {
        return;
    }
    LAST.set(Some((key, now)));
    record(|| {
        format!(
            "status ts={} feed={feed:?} accepted={accepted} context={:?} reason={reason} sample={} journal_ts={} flags={:#x}/{:#x} pips={:?} group={:?}",
            st.timestamp.0,
            st.reported_vehicle(),
            has_sample,
            journal_ts.0,
            st.flags,
            st.flags2,
            st.pips,
            st.fire_group,
        )
    });
}

pub fn display(source: &Source) {
    if !crate::launch::tracing_cockpit() {
        return;
    }
    use nexus_journal::companion::flags as f;
    let state = match source {
        Source::Offline => ("offline", "", 0),
        Source::Unavailable(reason) => ("unavailable", *reason, 0),
        Source::Reading { data, retained, .. } => {
            let warnings = data.flags
                & (f::OVER_HEATING | f::LOW_FUEL | f::BEING_INTERDICTED | f::IS_IN_DANGER);
            match retained {
                Some(reason) => ("historical", *reason, warnings),
                None => ("observed", "", warnings),
            }
        }
        #[cfg(debug_assertions)]
        Source::Fixture(_) => return,
    };
    thread_local! {
        static LAST: std::cell::Cell<(&'static str, &'static str, u32)> = const { std::cell::Cell::new(("", "", 0)) };
    }
    if LAST.replace(state) != state {
        record(|| {
            format!(
                "dashboard {} {} warning_bits={:#x}",
                state.0, state.1, state.2
            )
        });
    }
}

pub fn journal(
    at: Timestamp,
    live: bool,
    commander_changed: bool,
    ship_changed: bool,
    boundary: bool,
) {
    // Summarize ordinary bursts once per timestamp. Always retain boundaries.
    thread_local! {
        static LAST: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
    }
    if LAST.replace(at.0) != at.0 || boundary || commander_changed || ship_changed {
        record(|| {
            format!(
                "journal ts={} live={live} commander_change={commander_changed} ship_change={ship_changed} boundary={boundary}",
                at.0
            )
        });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn fixed_dashboard_trace_is_bounded_and_off_by_default() {
        super::record(|| panic!("unexpected formatting while disabled"));
        let mut data = Vec::new();
        super::write_trace(
            &mut data,
            std::iter::repeat_n("0123456789\n".into(), 1000),
            50,
        )
        .unwrap();
        assert!(data.len() <= 50);
        assert!(data.starts_with(b"0123456789\n"));
        assert!(data.ends_with(b"Trace limit reached\n"));
    }
}
