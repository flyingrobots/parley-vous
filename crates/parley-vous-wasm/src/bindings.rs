//! This module owns wit-bindgen's bindings for `wit/parley-vous.wit`: the imported ports, the
//! exported interfaces and the canonical ABI's lifting and lowering. All of it is generated, and
//! it is the crate's only `unsafe` code.

#![expect(
    unsafe_code,
    reason = "wit-bindgen's generated lifting and lowering is unsafe"
)]
#![expect(
    clippy::mem_forget,
    reason = "wit-bindgen's generated lowering hands a buffer to the host by forgetting it"
)]
#![expect(
    clippy::same_length_and_capacity,
    reason = "wit-bindgen's generated lifting rebuilds a Vec the canonical ABI allocated exactly"
)]

wit_bindgen::generate!({ world: "core", path: "../../wit" });

use crate::probe::Probe;

export!(Probe with_types_in self);
