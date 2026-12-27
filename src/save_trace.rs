//! Optional completion receipts for tools/save.py. The integrated server can finish
//! a blocking save after its control client has already received a timeout.
//! Includes neither the world path nor any player data.
use std::io::Write;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};

static ENABLED: LazyLock<bool> = LazyLock::new(|| std::env::var("IAF_SAVE_TRACE").as_deref() == Ok("1"));
static CYCLE: AtomicU64 = AtomicU64::new(0);

fn receipt(cycle: u64, stage: &str) {
    let _ = writeln!(std::io::stderr().lock(), "iceandfire:save {} {cycle} {stage}", std::process::id());
}

pub fn start() {
    if *ENABLED {
        receipt(CYCLE.fetch_add(1, Ordering::Relaxed) + 1, "start");
    }
}

pub fn complete() {
    if *ENABLED {
        receipt(CYCLE.load(Ordering::Relaxed), "complete");
    }
}
