//! This module owns what a `no_std` WebAssembly module needs from its crate, an allocator and a
//! panic handler, and the trap the module raises on a failure no port can report.

/// The allocator the bindings and the core allocate through. `cabi_realloc` reaches it too.
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

/// Ends the call into the module with a WebAssembly trap. The host sees the call fail and discards
/// the instance, whose heap may be inconsistent.
pub(crate) fn trap() -> ! {
    core::arch::wasm32::unreachable()
}

/// A panic traps: nothing outside the module could catch an unwind.
#[panic_handler]
fn trap_on_panic(_: &core::panic::PanicInfo<'_>) -> ! {
    trap()
}
