//! I2C Register definitions for ESP32 family
//!
//! This module provides low-level register access for I2C slave mode.

use core::ptr::{read_volatile, write_volatile};

/// I2C register block base addresses for different ESP32 variants
#[cfg(feature = "esp32")]
pub const I2C0_BASE: usize = 0x3FF53000;
#[cfg(feature = "esp32")]
pub const I2C1_BASE: usize = 0x3FF67000;

#[cfg(any(feature = "esp32c3", feature = "esp32c2"))]
pub const I2C0_BASE: usize = 0x60013000;

#[cfg(feature = "esp32c6")]
pub const I2C0_BASE: usize = 0x60004000;

#[cfg(feature = "esp32h2")]
pub const I2C0_BASE: usize = 0x60004000;

#[cfg(feature = "esp32s2")]
pub const I2C0_BASE: usize = 0x3F413000;
#[cfg(feature = "esp32s2")]
pub const I2C1_BASE: usize = 0x3F427000;

#[cfg(feature = "esp32s3")]
pub const I2C0_BASE: usize = 0x60013000;
#[cfg(feature = "esp32s3")]
pub const I2C1_BASE: usize = 0x60027000;

/// I2C Register offsets
pub mod offset {
    pub const SCL_LOW_PERIOD: usize = 0x00;
    pub const CTR: usize = 0x04;
    pub const SR: usize = 0x08;
    pub const TO: usize = 0x0C;
    pub const SLAVE_ADDR: usize = 0x10;
    pub const FIFO_ST: usize = 0x14;
    pub const FIFO_CONF: usize = 0x18;
    pub const DATA: usize = 0x1C;
    pub const INT_RAW: usize = 0x20;
    pub const INT_CLR: usize = 0x24;
    pub const INT_ENA: usize = 0x28;
    pub const INT_STATUS: usize = 0x2C;
    pub const SDA_HOLD: usize = 0x30;
    pub const SDA_SAMPLE: usize = 0x34;
    pub const SCL_HIGH_PERIOD: usize = 0x38;
    pub const SCL_START_HOLD: usize = 0x40;
    pub const SCL_RSTART_SETUP: usize = 0x44;
    pub const SCL_STOP_HOLD: usize = 0x48;
    pub const SCL_STOP_SETUP: usize = 0x4C;
    pub const FILTER_CFG: usize = 0x50;
    pub const CLK_CONF: usize = 0x54;
}

/// I2C Control register bits
pub mod ctr {
    pub const SDA_FORCE_OUT: u32 = 1 << 0;
    pub const SCL_FORCE_OUT: u32 = 1 << 1;
    pub const SAMPLE_SCL_LEVEL: u32 = 1 << 2;
    pub const RX_FULL_ACK_LEVEL: u32 = 1 << 3;
    pub const MS_MODE: u32 = 1 << 4;
    pub const TRANS_START: u32 = 1 << 5;
    pub const TX_LSB_FIRST: u32 = 1 << 6;
    pub const RX_LSB_FIRST: u32 = 1 << 7;
    pub const CLK_EN: u32 = 1 << 8;
    pub const ARBITRATION_EN: u32 = 1 << 9;
    pub const FSM_RST: u32 = 1 << 10;
    pub const CONF_UPGATE: u32 = 1 << 11;
}

/// I2C Status register bits
pub mod sr {
    pub const RESP_REC: u32 = 1 << 0;
    pub const SLAVE_RW: u32 = 1 << 1;
    pub const TIME_OUT: u32 = 1 << 2;
    pub const ARB_LOST: u32 = 1 << 3;
    pub const BUS_BUSY: u32 = 1 << 4;
    pub const SLAVE_ADDRESSED: u32 = 1 << 5;
    pub const BYTE_TRANS: u32 = 1 << 6;
    pub const RXFIFO_CNT: u32 = 0x3F << 8;
    pub const TXFIFO_CNT: u32 = 0x3F << 18;
    pub const SCL_MAIN_STATE_LAST: u32 = 0x7 << 24;
    pub const SCL_STATE_LAST: u32 = 0x7 << 28;
}

/// I2C Interrupt bits
pub mod int {
    pub const RXFIFO_WM: u32 = 1 << 0;
    pub const TXFIFO_WM: u32 = 1 << 1;
    pub const RXFIFO_OVF: u32 = 1 << 2;
    pub const END_DETECT: u32 = 1 << 3;
    pub const BYTE_TRANS_DONE: u32 = 1 << 4;
    pub const ARBITRATION_LOST: u32 = 1 << 5;
    pub const MST_TXFIFO_UDF: u32 = 1 << 6;
    pub const TRANS_COMPLETE: u32 = 1 << 7;
    pub const TIME_OUT: u32 = 1 << 8;
    pub const TRANS_START: u32 = 1 << 9;
    pub const NACK: u32 = 1 << 10;
    pub const TXFIFO_OVF: u32 = 1 << 11;
    pub const RXFIFO_UDF: u32 = 1 << 12;
    pub const SCL_ST_TO: u32 = 1 << 13;
    pub const SCL_MAIN_ST_TO: u32 = 1 << 14;
    pub const DET_START: u32 = 1 << 15;
    pub const SLAVE_STRETCH_DIS: u32 = 1 << 16;
    pub const GENERAL_CALL: u32 = 1 << 17;
}

/// I2C FIFO configuration bits
pub mod fifo_conf {
    pub const RXFIFO_WM_THRHD: u32 = 0x1F << 0;
    pub const TXFIFO_WM_THRHD: u32 = 0x1F << 5;
    pub const NONFIFO_EN: u32 = 1 << 10;
    pub const FIFO_ADDR_CFG_EN: u32 = 1 << 11;
    pub const RX_FIFO_RST: u32 = 1 << 12;
    pub const TX_FIFO_RST: u32 = 1 << 13;
    pub const NONFIFO_RX_THRES: u32 = 0x3F << 14;
    pub const NONFIFO_TX_THRES: u32 = 0x3F << 20;
}

/// Helper struct for safe register access
pub struct I2cRegisters {
    base: usize,
}

impl I2cRegisters {
    /// Create a new register accessor for the given base address
    pub unsafe fn new(base: usize) -> Self {
        Self { base }
    }

    /// Read a register
    #[inline]
    pub fn read(&self, offset: usize) -> u32 {
        unsafe { read_volatile((self.base + offset) as *const u32) }
    }

    /// Write a register
    #[inline]
    pub fn write(&self, offset: usize, value: u32) {
        unsafe { write_volatile((self.base + offset) as *mut u32, value) }
    }

    /// Modify a register using a closure
    #[inline]
    pub fn modify<F>(&self, offset: usize, f: F)
    where
        F: FnOnce(u32) -> u32,
    {
        let value = self.read(offset);
        self.write(offset, f(value));
    }

    /// Set specific bits in a register
    #[inline]
    pub fn set_bits(&self, offset: usize, bits: u32) {
        self.modify(offset, |v| v | bits);
    }

    /// Clear specific bits in a register
    #[inline]
    pub fn clear_bits(&self, offset: usize, bits: u32) {
        self.modify(offset, |v| v & !bits);
    }
}
