#![no_std]
#![doc = include_str!("../README.md")]

//! ESP32 I2C Slave Driver
//!
//! This crate provides I2C slave mode functionality for ESP32 family processors.

pub mod config;
pub mod error;
mod registers;
pub mod slave;

pub use config::I2cSlaveConfig;
pub use error::{Error, Result};
pub use slave::I2cSlave;

/// I2C slave address type (7-bit or 10-bit)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressMode {
    /// 7-bit addressing mode
    SevenBit,
    /// 10-bit addressing mode
    TenBit,
}

/// I2C slave event types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlaveEvent {
    /// Master has written data to slave
    WriteReceived,
    /// Master is requesting data from slave
    ReadRequested,
    /// Transaction completed
    TransactionComplete,
    /// Error occurred
    Error,
}

/// Maximum size for I2C slave buffers
pub const MAX_BUFFER_SIZE: usize = 256;
