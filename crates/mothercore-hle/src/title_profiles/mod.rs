//! Title-specific profile descriptors hosted behind neutral boundaries.
//!
//! Engine modules in this crate keep the runtime behaviour and state machines;
//! the exact build hashes, offsets and address-check tables live in these
//! profile modules. Public identifiers describe supported profiles rather than
//! vendor or model names.

pub mod vehicle;
pub mod weather;
