//! Sherex AMD 2.0.29: the card's memory the system moved to the PC's, brought back.
//!
//! **What the players' logs show** (3,790 games sent to the Discord channel, 13-14/12). On an 8 GB
//! card the game runs at the card's budget the whole time: the detail governor sits at its last
//! steps, and what still grows (the texture objects, the streamed geometry's pieces, the copies of
//! title memory, the driver's own) takes the card past the budget after an hour or two. The system
//! then moves some of the game's memory to the PC's (the "PC's shared with the card" grows: 1.27
//! -> 2.12 GB in one four-hour game), and from then on the card reads it across the bus: 26 -> 12
//! fps in that game, 29 % of the games of 30 minutes or more lost over a quarter of their frame
//! rate. The system never moves it back by itself, even with room again (test 43: 600 MB free and
//! the moved memory stayed): only what the title lets go and makes again lands on the card again,
//! which is why the players see it come back "only when entering a shop".
//!
//! **What this does.** Once a second it reads the system's counts: the PC's memory shared with the
//! card, less what the layer itself keeps there, is what the system moved (its lowest value in
//! the run is the base: the driver's own). When that is [`least_mb`] over the base, the card has
//! [`ROOM_LEAST`] free under its budget, and the last time was [`COOLDOWN_MS`] ago, it takes the
//! card to itself (`crate::residency::alone`: no list is sent meanwhile), waits until the card has
//! run what was sent ([`crate::host::Host::wait_queues_idle`], at most [`IDLE_WAIT_MS`]: past that
//! it gives up, the card may be waiting for something only the title signals), and evicts and
//! makes resident again the layer's card heaps (buffers, streamed geometry, ray tracing) and the
//! copies of title memory that are buffers of their own. The system then places them where they
//! prefer to be, the card's memory, as far as it has room. One stop of the frames (a few hundred
//! ms) instead of a game at half its rate.
//!
//! `LARP_VRAM_RECOVER`: `0` off, `1` on; unset, on where the card's budget is tight (8 GB cards,
//! `crate::cardmem::tight_budget`). `LARP_VRAM_RECOVER_MB` (default 192) is how much must have
//! moved. Each run says what it did, and five seconds later what the system's count shows.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The lowest "shared less the layer's" seen in the run (bytes): the driver's own, not moved.
static BASE: AtomicU64 = AtomicU64::new(u64::MAX);
/// When the last run was (ms since the start; 0: none yet).
static LAST: AtomicU64 = AtomicU64::new(0);
/// What had moved before the last run (bytes), for the line five seconds later (0: said).
static BEFORE: AtomicU64 = AtomicU64::new(0);
/// Runs so far, and runs given up.
static RUNS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

/// The first minutes of a run only learn the base: the menus, the loading and the first streaming.
const SETTLE_MS: u64 = 180_000;
/// The least time between two runs.
const COOLDOWN_MS: u64 = 120_000;
/// The least room under the card's budget a run asks for: what comes back has to fit somewhere.
const ROOM_LEAST: u64 = 128 << 20;
/// How long a run waits for the card to finish what was sent before it gives up.
const IDLE_WAIT_MS: u32 = 1_000;
/// When the line after a run is said.
const AFTER_MS: u64 = 5_000;

fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var("LARP_VRAM_RECOVER").ok().map(|v| v.trim().to_ascii_lowercase());
        let on = match asked.as_deref() {
            Some("0" | "off" | "false") => false,
            Some("1" | "on" | "true") => true,
            // Sherex AMD 2.1.28: off unless asked. The player's 63-minute test of 14/12 (RX 6600) ran it
            // four times (21-30 ms each) and five seconds later the memory in the PC's was the same
            // (415 -> 419, 477 -> 477, 496 -> 496, 518 -> 519 MB): what the system moved is not in these
            // heaps, or the system does not bring it back this way.
            _ => false,
        };
        tracing::info!(
            on,
            least_mb = least_mb() >> 20,
            "VRAM recovery (Sherex AMD 2.0.29): the card's memory the system moved to the PC's is made resident \
             again when there is room (LARP_VRAM_RECOVER)"
        );
        on
    })
}

/// How much must have moved before a run (`LARP_VRAM_RECOVER_MB`, default 192), in bytes.
fn least_mb() -> u64 {
    static LEAST: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    *LEAST.get_or_init(|| {
        std::env::var("LARP_VRAM_RECOVER_MB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .filter(|&mb| mb > 0)
            .unwrap_or(192)
            << 20
    })
}

/// Whether a run is due: `moved` bytes over the base, `room` under the card's budget, `now` and the
/// last run in ms since the start (0: none yet).
fn due(moved: u64, room: u64, now: u64, last: u64, least: u64) -> bool {
    now >= SETTLE_MS && moved >= least && room >= ROOM_LEAST && (last == 0 || now >= last + COOLDOWN_MS)
}

/// Once a second (`crate::host`'s sweep).
pub(crate) fn second() {
    if !enabled() {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let Some([own, shared]) = host.video_memory_groups() else { return };
    let (budget, used) = (own[0], own[1]);
    let layer_pc = crate::hostmem::now().total(crate::hostmem::Place::Pc);
    let swap = shared[1].saturating_sub(layer_pc);
    BASE.fetch_min(swap, Relaxed);
    let moved = swap.saturating_sub(BASE.load(Relaxed));
    let now = crate::host::now_ms();
    let last = LAST.load(Relaxed);
    let before = BEFORE.load(Relaxed);
    if before != 0 && now >= last + AFTER_MS {
        BEFORE.store(0, Relaxed);
        tracing::info!(
            moved_before_mb = before >> 20,
            moved_now_mb = moved >> 20,
            card_mb = used >> 20,
            budget_mb = budget >> 20,
            "VRAM recovery: five seconds later, the card's memory in the PC's {} MB (was {} MB)",
            moved >> 20,
            before >> 20
        );
    }
    if !due(moved, budget.saturating_sub(used), now, last, least_mb()) {
        return;
    }
    LAST.store(now, Relaxed);
    run(host, moved, budget, used);
}

fn run(host: &crate::host::Host, moved: u64, budget: u64, used: u64) {
    use windows::Win32::Graphics::Direct3D12::ID3D12Pageable;
    use windows::core::Interface;
    let heaps = crate::heaps::card_heaps();
    let copies = crate::shadow::card_copies();
    let bytes: u64 = heaps.iter().map(|h| h.1).chain(copies.iter().map(|c| c.1)).sum();
    let pageables: Vec<Option<ID3D12Pageable>> = heaps
        .iter()
        .filter_map(|(h, _)| h.cast::<ID3D12Pageable>().ok())
        .chain(copies.iter().filter_map(|(c, _)| c.cast::<ID3D12Pageable>().ok()))
        .map(Some)
        .collect();
    if pageables.is_empty() {
        return;
    }
    let started = std::time::Instant::now();
    let result: Result<(), String> = crate::residency::alone(|| {
        if !host.wait_queues_idle(IDLE_WAIT_MS) {
            return Err(format!("the card did not finish what was sent within {IDLE_WAIT_MS} ms"));
        }
        // SAFETY: the layer's own heaps and committed buffers, alive (the lists hold them), which no
        // list being run or to be sent names until this returns: the card has run everything sent
        // ([`Host::wait_queues_idle`]) and no submission goes out meanwhile (`residency::alone`).
        unsafe { host.device.Evict(&pageables) }.map_err(|e| format!("evict: {e}"))?;
        // SAFETY: as above; made resident before anything is sent again.
        if let Err(e) = unsafe { host.device.MakeResident(&pageables) } {
            // Never leave one evicted (the next list naming it would lose the device): one by one.
            let left = pageables
                .iter()
                // SAFETY: as above.
                .filter(|p| unsafe { host.device.MakeResident(std::slice::from_ref(*p)) }.is_err())
                .count();
            return Err(format!("make resident: {e}; one by one, {left} not made resident"));
        }
        Ok(())
    });
    let ms = started.elapsed().as_millis() as u64;
    match result {
        Ok(()) => {
            RUNS[0].fetch_add(1, Relaxed);
            BEFORE.store(moved.max(1), Relaxed);
            tracing::info!(
                moved_mb = moved >> 20,
                card_mb = used >> 20,
                budget_mb = budget >> 20,
                heaps = heaps.len(),
                copies = copies.len(),
                paged_mb = bytes >> 20,
                ms,
                runs = RUNS[0].load(Relaxed),
                "VRAM recovery: {} MB of the card's memory had moved to the PC's; the layer's card heaps and copies \
                 evicted and made resident again in {ms} ms",
                moved >> 20
            );
        }
        Err(why) => {
            RUNS[1].fetch_add(1, Relaxed);
            tracing::warn!(moved_mb = moved >> 20, ms, given_up = RUNS[1].load(Relaxed), "VRAM recovery: given up: {why}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1 << 20;

    #[test]
    fn a_run_waits_for_the_settling_the_amount_the_room_and_the_cooldown() {
        let least = 192 * MB;
        // Too early in the run.
        assert!(!due(500 * MB, 500 * MB, SETTLE_MS - 1, 0, least));
        // Not enough moved.
        assert!(!due(100 * MB, 500 * MB, SETTLE_MS, 0, least));
        // No room for it to come back to.
        assert!(!due(500 * MB, 64 * MB, SETTLE_MS, 0, least));
        // Due.
        assert!(due(500 * MB, 500 * MB, SETTLE_MS, 0, least));
        // Not again before the cooldown, and again after it.
        let last = SETTLE_MS + 10_000;
        assert!(!due(500 * MB, 500 * MB, last + COOLDOWN_MS - 1, last, least));
        assert!(due(500 * MB, 500 * MB, last + COOLDOWN_MS, last, least));
    }
}
