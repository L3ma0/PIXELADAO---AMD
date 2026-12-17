//! Per-device cache of TLAS sizing results, not acceleration structures.
//! GPU addresses are not dereferenced by the sizing query. Retain the full
//! address anyway so future callers with different inputs cannot collide.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS as Inputs,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO as Info,
    D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
};

const CAPACITY: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Key {
    flags: i32,
    count: u32,
    layout: i32,
    instances: u64,
}

impl Key {
    fn of(inputs: &Inputs) -> Option<Self> {
        if inputs.Type != D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL {
            return None;
        }
        Some(Self {
            flags: inputs.Flags.0,
            count: inputs.NumDescs,
            layout: inputs.DescsLayout.0,
            // SAFETY: TOP_LEVEL selects the InstanceDescs union member.
            instances: unsafe { inputs.Anonymous.InstanceDescs },
        })
    }
}

#[derive(Default)]
struct Entries {
    values: HashMap<Key, Info>,
    order: VecDeque<Key>,
}

impl Entries {
    fn insert(&mut self, key: Key, info: Info) {
        // Do not persist an unsupported/failed sizing result. Concurrent
        // misses for one key may both query, but retain only one entry.
        if info.ResultDataMaxSizeInBytes == 0 || self.values.contains_key(&key) {
            return;
        }
        if self.values.len() == CAPACITY {
            if let Some(old) = self.order.pop_front() {
                self.values.remove(&old);
            }
        }
        self.order.push_back(key);
        self.values.insert(key, info);
    }
}

#[derive(Default)]
pub(super) struct TlasPrebuildCache {
    entries: Mutex<Entries>,
    hits: AtomicU64,
    misses: AtomicU64,
    driver_queries: AtomicU64,
    driver_us: AtomicU64,
}

impl TlasPrebuildCache {
    pub(super) fn query(
        &self,
        inputs: &Inputs,
        enabled: bool,
        query: impl FnOnce() -> Info,
    ) -> Info {
        let key = enabled.then(|| Key::of(inputs)).flatten();
        if let Some(key) = key {
            let hit = self
                .entries
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .values
                .get(&key)
                .copied();
            if let Some(info) = hit {
                self.hits.fetch_add(1, Relaxed);
                return info;
            }
            self.misses.fetch_add(1, Relaxed);
        }
        // No cache lock during the driver call. BLAS always uses this path.
        let began = Instant::now();
        let info = query();
        self.driver_us.fetch_add(
            began.elapsed().as_micros().min(u128::from(u64::MAX)) as u64,
            Relaxed,
        );
        self.driver_queries.fetch_add(1, Relaxed);
        if let Some(key) = key {
            self.entries
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(key, info);
        }
        info
    }

    pub(super) fn report(&self) {
        tracing::info!(
            hits = self.hits.load(Relaxed),
            misses = self.misses.load(Relaxed),
            driver_queries = self.driver_queries.load(Relaxed),
            driver_cpu_ms = self.driver_us.load(Relaxed) as f64 / 1e3,
            "RT prebuild sizing totals (TLAS cache only; CPU driver calls, not GPU build time)"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use windows::Win32::Graphics::Direct3D12::*;

    fn inputs(count: u32) -> Inputs {
        Inputs {
            Type: D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL,
            NumDescs: count,
            DescsLayout: D3D12_ELEMENTS_LAYOUT_ARRAY,
            Anonymous: D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS_0 {
                InstanceDescs: 256,
            },
            ..Default::default()
        }
    }

    fn result() -> Info {
        Info {
            ResultDataMaxSizeInBytes: 4096,
            ScratchDataSizeInBytes: 2048,
            UpdateScratchDataSizeInBytes: 1024,
        }
    }

    #[test]
    fn repeated_tlas_queries_reuse_all_three_driver_sizes() {
        let cache = TlasPrebuildCache::default();
        let calls = Cell::new(0);
        for _ in 0..1024 {
            let info = cache.query(&inputs(8), true, || {
                calls.set(calls.get() + 1);
                result()
            });
            assert_eq!(info, result());
        }
        assert_eq!(calls.get(), 1);
        assert_eq!(cache.hits.load(Relaxed), 1023);
    }

    #[test]
    fn every_tlas_input_field_distinguishes_cached_results() {
        let cache = TlasPrebuildCache::default();
        let original = inputs(8);
        cache.query(&original, true, result);
        let mut changed = [original; 4];
        changed[0].NumDescs += 1;
        changed[1].Flags = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_BUILD_FLAG_PERFORM_UPDATE;
        changed[2].DescsLayout = D3D12_ELEMENTS_LAYOUT_ARRAY_OF_POINTERS;
        changed[3].Anonymous.InstanceDescs = 512;
        for input in changed {
            assert_eq!(cache.query(&input, true, result), result());
        }
        assert_eq!(cache.misses.load(Relaxed), 5);
    }

    #[test]
    fn blas_disabled_and_zero_results_never_use_the_tlas_cache() {
        let cache = TlasPrebuildCache::default();
        let mut blas = inputs(8);
        blas.Type = D3D12_RAYTRACING_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL;
        for _ in 0..2 {
            cache.query(&blas, true, result);
            cache.query(&inputs(8), false, result);
            cache.query(&inputs(9), true, Info::default);
        }
        assert_eq!(cache.driver_queries.load(Relaxed), 6);
        assert!(cache.entries.lock().unwrap().values.is_empty());
    }

    #[test]
    fn capacity_and_duplicate_insertions_are_bounded() {
        let mut entries = Entries::default();
        for count in 0..=CAPACITY as u32 {
            let key = Key::of(&inputs(count)).unwrap();
            entries.insert(key, result());
            entries.insert(key, result());
        }
        assert_eq!(entries.values.len(), CAPACITY);
        assert_eq!(entries.order.len(), CAPACITY);
        assert!(!entries.values.contains_key(&Key::of(&inputs(0)).unwrap()));
    }
}
