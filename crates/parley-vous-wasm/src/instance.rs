//! This module owns the state a module instance keeps between calls: the one [`Bridge`] that holds
//! its runs by handle. It is the crate's only `unsafe` code outside the bindings.

#![expect(
    unsafe_code,
    reason = "a static needs Sync, which a RefCell is not; the module has one thread"
)]

// The `unsafe impl Sync` below rests on there being one thread: a build with shared memory and
// atomics could run the module on several, so it is refused here rather than left unsound.
#[cfg(target_feature = "atomics")]
compile_error!("the bridge's state assumes one thread; a build with atomics needs a lock");

use core::cell::RefCell;

use parley_vous_core::bridge::Bridge;

use crate::runtime::trap;

/// The instance's bridge.
struct Instance(RefCell<Option<Bridge>>);

// SAFETY: `Sync` lets `BRIDGE` be shared between threads, and there is only one: the module is
// built for `wasm32-unknown-unknown` without the `atomics` feature (refused above), so it has no
// shared memory and no thread can be spawned, and every export runs on the one thread that calls
// the instance. Re-entry on that thread (a host that calls an export from inside an import, which
// the boundary's contract forbids) finds the cell borrowed and traps in `with_bridge`; it never
// aliases the bridge.
unsafe impl Sync for Instance {}

static BRIDGE: Instance = Instance(RefCell::new(None));

/// Calls `operation` with the instance's bridge. A call that re-enters it while it is borrowed is a
/// host that broke the contract, and traps: the instance is then discarded.
pub(crate) fn with_bridge<T>(operation: impl FnOnce(&mut Bridge) -> T) -> T {
    let Ok(mut bridge) = BRIDGE.0.try_borrow_mut() else {
        trap()
    };
    operation(bridge.get_or_insert_with(|| {
        Bridge::with_callbacks(crate::bindings::parley_vous::core::callbacks::invoke)
    }))
}
