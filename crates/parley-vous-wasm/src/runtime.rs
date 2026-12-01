//! This module owns what a `no_std` WebAssembly module needs from its crate: an allocator and a
//! panic handler.

/// The allocator the bindings and the core allocate through. `cabi_realloc` reaches it too.
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

/// A panic traps: the call into the core fails, and the adapter discards the instance.
#[panic_handler]
fn trap_on_panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}
