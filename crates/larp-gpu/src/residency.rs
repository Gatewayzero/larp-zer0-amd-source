//! Residency priorities of the card memory the layer makes.
//!
//! Past its budget, the system moves allocations of the process out of the
//! card's memory into the PC's, and the card then reads them over the bus.
//! Without a priority the system has no way to tell a render target the
//! next pass writes from a streamed texture no draw has read for a minute,
//! and it may move either. `ID3D12Device1::SetResidencyPriority` tells it
//! which to keep: the system moves allocations of lower priority first.
//!
//! What every frame reads or writes is given [`HIGH`]: the alias pool's
//! heaps (render targets and the textures of the title's passes), the
//! title's texture objects, the fed graphics heap, binding's scratch and
//! tables, and what frame generation and sharpening make. Everything else
//! (streamed textures, geometry, host copies of title memory, ray tracing)
//! keeps the default, normal. Diagnostics' memory is given low priority.
//! A priority is set once, where the object is counted
//! (`crate::hostmem::committed`, `crate::hostmem::heap`), and only for
//! objects in the card's memory: objects that own their memory (heaps and
//! committed resources), never placed resources.
//!
//! Only the order of demotion changes: nothing is made, dropped or kept
//! that would not be otherwise, and a priority changes nothing while the
//! process is within its budget. The textures D3D12 Memory Allocator places
//! (`crate::texheap`) are not counted here and keep the default.
//!
//! `LARP_RESIDENCY_PRIORITY=0` (or `off`) sets none, as before.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use crate::hostmem::{Place, Pool};

/// The priority of what every frame uses. Above it the system's
/// documentation advises against (`MAXIMUM` is not guaranteed).
const HIGH: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_HIGH;
/// The priority of memory the game can do without.
const LOW: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_LOW;
/// Between normal and [`HIGH`]: what the frame reads but can be slower
/// over the bus than its targets (geometry, ray tracing).
const ELEVATED: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY(0x8C00_0000u32 as i32);

/// The priority of `pool`'s memory in the card, or `None` for the default
/// (normal, no call).
pub(crate) fn of(pool: Pool) -> Option<D3D12_RESIDENCY_PRIORITY> {
    match pool {
        Pool::AliasPool | Pool::Textures | Pool::FedHeap | Pool::Bind | Pool::FrameGen | Pool::Sharpen => Some(HIGH),
        Pool::Diagnostics => Some(LOW),
        Pool::Streamed
        | Pool::RayReconstruction
        | Pool::Copies
        | Pool::Geometry
        | Pool::RayTracing
        | Pool::Upload
        | Pool::ReadBack => None,
    }
}

/// The priority [`set`] gives `pool`'s memory in the card. Beyond [`of`]
/// (kept as it is for the zeroed buffers' choice in `crate::heaps`): the
/// host copies of title memory every frame reads go with the targets, and
/// geometry and ray tracing above the streamed textures. Without it they
/// all stood at normal with the streamed textures, and past the budget the
/// system moved copies out first: after a settings change the frame read
/// them over the bus (38 fps to 20 at 4K with FSR quality). SAS's priorities
/// of 1.6 (from larpcity 6308c71 by eyyun, 7bbcc2e by Doffi4).
fn priority(pool: Pool) -> Option<D3D12_RESIDENCY_PRIORITY> {
    match pool {
        Pool::Copies => Some(HIGH),
        Pool::Geometry | Pool::RayTracing => Some(ELEVATED),
        _ => of(pool),
    }
}

/// Whether priorities are set (`LARP_RESIDENCY_PRIORITY`).
fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_RESIDENCY_PRIORITY", "residency priorities of the card memory the frame uses")
}

/// Objects given a priority, and calls that failed.
static SET: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);

/// Gives `object` (a heap or a committed resource, just made for `pool`
/// at `place`) its pool's priority, if it has one and lies in the card.
pub(crate) fn set(object: &ID3D12Object, pool: Pool, place: Place) {
    if place != Place::Card {
        return;
    }
    let Some(priority) = priority(pool) else { return };
    if !on() {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let (Ok(device), Ok(pageable)) = (host.device.cast::<ID3D12Device1>(), object.cast::<ID3D12Pageable>()) else {
        failed(pool, "no ID3D12Device1 or not a pageable object");
        return;
    };
    // SAFETY: one live pageable object of this device and its priority.
    match unsafe { device.SetResidencyPriority(1, &Some(pageable), &priority) } {
        Ok(()) => {
            if SET.fetch_add(1, Relaxed) == 0 {
                tracing::info!(
                    "residency priority: the card memory every frame uses (alias pool, texture objects, fed heap, \
                     binding, frame generation, sharpening, copies of title memory; geometry and ray tracing next) is kept in the card ahead of the rest when the system \
                     moves memory out (LARP_RESIDENCY_PRIORITY=0 turns it off)"
                );
            }
        }
        Err(e) => failed(pool, &e.to_string()),
    }
}

/// Counts a failure and says the first.
fn failed(pool: Pool, why: &str) {
    static SAID: AtomicBool = AtomicBool::new(false);
    FAILED.fetch_add(1, Relaxed);
    if !SAID.swap(true, Relaxed) {
        tracing::warn!(pool = pool.name(), why, "residency priority: not set (said once; counted)");
    }
}

/// Objects given a priority so far, and those whose call failed.
pub(crate) fn counts() -> (u64, u64) {
    (SET.load(Relaxed), FAILED.load(Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frame_pools_are_high_and_the_rest_default() {
        for pool in crate::hostmem::POOLS {
            let want = match pool {
                Pool::AliasPool | Pool::Textures | Pool::FedHeap | Pool::Bind | Pool::FrameGen | Pool::Sharpen => {
                    Some(D3D12_RESIDENCY_PRIORITY_HIGH)
                }
                Pool::Diagnostics => Some(D3D12_RESIDENCY_PRIORITY_LOW),
                _ => None,
            };
            assert_eq!(of(pool), want, "{pool:?}");
        }
    }

    #[test]
    fn high_stays_below_maximum() {
        assert!(HIGH.0 < D3D12_RESIDENCY_PRIORITY_MAXIMUM.0);
        assert!(LOW.0 < D3D12_RESIDENCY_PRIORITY_NORMAL.0);
    }
}
