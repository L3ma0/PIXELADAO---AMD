//! Release-build texture measurements. CPU stage times may overlap (a drain
//! can include detiling); they must not be added together or called GPU time.
//! Enabled with the memory log, or explicitly with LARP_TEXTURE_STATS=1.
//! Only interval aggregates are retained, never a per-texture event list.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(crate) enum Stage {
    Drain,
    DrainRead,
    DrainWait,
    CpuDetile,
    LoadedDetile,
    ReadyWait,
    CacheTrim,
}

const NAMES: [&str; 7] = [
    "drain",
    "drain_read",
    "drain_wait",
    "cpu_detile",
    "loaded_detile",
    "ready_wait",
    "cache_trim",
];
static CALLS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
static US: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];
static MAX_US: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

#[derive(Clone, Copy)]
pub(crate) enum Count {
    CacheActiveHit,
    CacheKeptHit,
    CacheMiss,
    CacheDuplicate,
    CacheDrop,
    CacheDropBytes,
    CpuDetileBytes,
    GpuPreparedBytes,
    LoadedInline,
    LoadedQueued,
}

static COUNTS: [AtomicU64; 10] = [const { AtomicU64::new(0) }; 10];

fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| match std::env::var("LARP_TEXTURE_STATS").as_deref() {
        Ok("0") => false,
        Ok("1") => true,
        _ => std::env::var("LARP_MEM_LOG").as_deref() == Ok("1"),
    })
}

pub(crate) fn count(which: Count, n: u64) {
    if enabled() {
        COUNTS[which as usize].fetch_add(n, Relaxed);
    }
}

pub(crate) struct Span {
    stage: Stage,
    start: Instant,
}

pub(crate) fn begin(stage: Stage) -> Option<Span> {
    enabled().then(|| Span {
        stage,
        start: Instant::now(),
    })
}

impl Drop for Span {
    fn drop(&mut self) {
        let i = self.stage as usize;
        let us = self.start.elapsed().as_micros().min(u128::from(u64::MAX)) as u64;
        CALLS[i].fetch_add(1, Relaxed);
        US[i].fetch_add(us, Relaxed);
        MAX_US[i].fetch_max(us, Relaxed);
    }
}

/// Called on the host reporting thread, with no texture/registry lock held.
/// Atomics are approximate interval samples across concurrent workers.
pub(crate) fn second() {
    if !enabled() {
        return;
    }
    static LAST: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);
    let now = Instant::now();
    let seconds = {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let Some(previous) = *last else {
            *last = Some(now);
            return;
        };
        let elapsed = now.duration_since(previous);
        if elapsed < Duration::from_secs(10) {
            return;
        }
        *last = Some(now);
        elapsed.as_secs_f64()
    };
    for (i, stage) in NAMES.iter().enumerate() {
        let calls = CALLS[i].swap(0, Relaxed);
        let total = US[i].swap(0, Relaxed);
        let max = MAX_US[i].swap(0, Relaxed);
        tracing::info!(
            stage,
            seconds,
            calls,
            cpu_total_ms = total as f64 / 1e3,
            cpu_max_ms = max as f64 / 1e3,
            "texture perf stage (overlapping CPU wall times)"
        );
    }
    let c = COUNTS.each_ref().map(|c| c.swap(0, Relaxed));
    let mib = |i: usize| c[i] as f64 / (1u64 << 20) as f64;
    tracing::info!(
        seconds,
        cache_active_hits = c[0],
        cache_kept_hits = c[1],
        cache_misses = c[2],
        cache_duplicates = c[3],
        cache_drops = c[4],
        cache_dropped_mib = mib(5),
        cpu_detile_padded_mib = mib(6),
        gpu_tiled_source_mib = mib(7),
        loaded_inline = c[8],
        loaded_queued = c[9],
        "texture perf counts (output footprints and tiled sources are distinct volumes, not VRAM usage)"
    );
}
