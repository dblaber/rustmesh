//! SX126x LoRa transceiver driver, transport-agnostic.
//!
//! The radio talks to a [`LoraBus`]: SPI with out-of-band chip select held
//! across a whole frame, plus GPIO access for RESET/BUSY (and optionally an
//! IRQ line, which this driver never needs because BUSY polling and IRQ-status
//! register reads are sufficient).
//!
//! Layout: [`bus`] = transport trait, [`ops`] = opcode/IRQ constants,
//! [`radio`] = the [`Sx1262`] driver. All items are re-exported here so
//! dependents can keep importing from the crate root.

pub mod bus;
pub mod ops;
/// Experimental RadioLib/Semtech spectral-scan support. The patch is volatile
/// and must be uploaded after every power cycle; see `patch_scan` for its
/// origin and licence.
pub mod patch_scan;
pub mod radio;
pub mod spectrum;

pub use bus::{BusError, LoraBus, Pin};
pub use ops::*;
pub use patch_scan::SX126X_PATCH_SCAN;
pub use radio::{
    rssi_inst_plausible, CadStart, Error, HeaderType, LoRaParams, PacketType, Result, Sx1262,
};
pub use spectrum::SPECTRAL_SCAN_RESULT_BINS;
