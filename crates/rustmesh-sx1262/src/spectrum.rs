//! Experimental SX1262 spectral-scan operations.
//!
//! This module follows RadioLib's SX126x spectral-scan example. It is not a
//! documented packet-interface spectrum analyzer: the chip needs a volatile
//! binary patch, and the patch can have undocumented side effects. Callers
//! must opt in explicitly, upload the patch after every power cycle, and keep
//! the radio out of normal relay operation while this mode is active.

use crate::bus::LoraBus;
use crate::ops::*;
use crate::patch_scan::SX126X_PATCH_SCAN;
use crate::radio::{Error, Result, Sx1262};

/// Number of 16-bit power bins returned by one spectral-scan result read.
pub const SPECTRAL_SCAN_RESULT_BINS: usize = SPECTRAL_SCAN_BINS;

/// RadioLib's default FSK example uses 4.8 kbit/s and 5 kHz deviation.
/// These values are only the modem setup needed by the patched scan engine;
/// they are not a claim about a normal GFSK packet link.
fn fsk_bit_rate_raw() -> u32 {
    ((32_000_000u64 * 32) / 4_800) as u32
}

fn fsk_frequency_deviation_raw() -> u32 {
    ((5_000u64 << 25) / 32_000_000) as u32
}

impl<B: LoraBus> Sx1262<B> {
    /// Upload the volatile spectral-scan patch. The patch memory is at
    /// `0x8000`; each word is written big-endian, exactly as RadioLib does.
    /// The caller must repeat this after a reset or power cycle.
    pub fn upload_spectral_scan_patch(&mut self) -> Result<()> {
        self.standby_rc()?;
        self.write_register(REG_PATCH_UPDATE_ENABLE, &[0x10])?;
        for (i, word) in SX126X_PATCH_SCAN.iter().enumerate() {
            let addr = REG_PATCH_MEMORY_BASE + (i as u16) * 4;
            self.write_register(addr, &word.to_be_bytes())?;
        }
        self.write_register(REG_PATCH_UPDATE_ENABLE, &[0x00])?;
        self.cmd(OP_PRAM_UPDATE, &[])
    }

    /// Prepare the FSK modem shape used by RadioLib's spectral-scan example.
    /// `rx_bw_code` is the SX126x GFSK receive-bandwidth code (0x0A = 234.3
    /// kHz in the reference example). No packet is transmitted by this setup.
    pub fn prepare_spectral_scan(&mut self, freq_hz: u32, rx_bw_code: u8) -> Result<()> {
        self.standby_rc()?;
        self.set_gfsk()?;
        self.set_rf_frequency(freq_hz)?;
        let br = fsk_bit_rate_raw();
        let dev = fsk_frequency_deviation_raw();
        self.cmd(
            OP_SET_MODULATION,
            &[
                (br >> 16) as u8,
                (br >> 8) as u8,
                br as u8,
                0x00, // no data shaping
                rx_bw_code,
                (dev >> 16) as u8,
                (dev >> 8) as u8,
                dev as u8,
            ],
        )?;
        // RadioLib's beginFSK shape: 16-bit preamble with the 8-bit detector,
        // two-byte sync word, variable packet length, no address filtering or
        // whitening. The reference example enables its 2-byte inverted CRC;
        // retain that shape even though the patched scan does not demodulate a
        // normal packet.
        self.cmd(
            OP_SET_PACKET_PARAMS,
            &[0x00, 0x10, 0x04, 0x02, 0x00, 0x00, 0xFF, 0x06, 0x00],
        )?;
        self.write_register(REG_GFSK_SYNC_WORD, &[0x12, 0xAD])?;
        self.write_register(REG_CRC_INITIAL_MSB, &[0x1D, 0x0F])?;
        self.write_register(REG_CRC_POLYNOMIAL_MSB, &[0x10, 0x21])
    }

    /// Start one patched scan. `samples` is the number of RSSI samples per
    /// power bin; fewer samples give better temporal resolution. `window` and
    /// `interval` use RadioLib's register encoding.
    pub fn spectral_scan_start(&mut self, samples: u16, window: u8, interval: u8) -> Result<()> {
        if samples == 0 {
            return Err(Error::BadArg("spectral scan needs at least one sample"));
        }
        if !(10..=12).contains(&interval) {
            return Err(Error::BadArg("spectral scan interval must be 10, 11 or 12"));
        }
        self.spectral_scan_abort()?;
        self.write_register(REG_RSSI_AVG_WINDOW, &[window])?;
        // RadioLib uses the spectral-scan gain, not the ordinary boosted RX
        // gain, and infinite RX while the patch collects its histogram.
        self.write_register(REG_RX_GAIN, &[0xCB])?;
        self.cmd(OP_SET_RX, &[0xFF, 0xFF, 0xFF])?;
        self.cmd(
            OP_SET_SPECTR_SCAN_PARAMS,
            &[(samples >> 8) as u8, samples as u8, interval],
        )
    }

    /// Abort the patched scan by clearing its averaging-window register.
    pub fn spectral_scan_abort(&mut self) -> Result<()> {
        self.write_register(REG_RSSI_AVG_WINDOW, &[0x00])
    }

    /// Read the patch's status register. `Ok(0xFF)` means completed; other
    /// values are ongoing/aborted/none and are returned so the caller can
    /// apply its own bounded wait and error policy.
    pub fn spectral_scan_status(&mut self) -> Result<u8> {
        Ok(self
            .read_register(REG_SPECTRAL_SCAN_STATUS, 1)?
            .first()
            .copied()
            .unwrap_or(0))
    }

    /// Read the 33 big-endian 16-bit power bins. The values are counts, not
    /// calibrated dBm; RadioLib's plotting example maps the first bin to
    /// -11 dBm and subsequent bins downward in 4 dB steps.
    pub fn spectral_scan_result(&mut self) -> Result<[u16; SPECTRAL_SCAN_RESULT_BINS]> {
        let bytes = self.read_register(REG_SPECTRAL_SCAN_RESULT, 2 * SPECTRAL_SCAN_RESULT_BINS)?;
        if bytes.len() != 2 * SPECTRAL_SCAN_RESULT_BINS {
            return Err(Error::Bus(crate::bus::BusError::Io(
                "short spectral-scan result".into(),
            )));
        }
        let mut out = [0u16; SPECTRAL_SCAN_RESULT_BINS];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = u16::from_be_bytes([bytes[i * 2], bytes[i * 2 + 1]]);
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::{fsk_bit_rate_raw, fsk_frequency_deviation_raw};

    #[test]
    fn reference_fsk_values_are_stable() {
        assert_eq!(fsk_bit_rate_raw(), 213_333);
        assert_eq!(fsk_frequency_deviation_raw(), 5_242);
    }
}
