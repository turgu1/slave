//! Error types for I2C slave operations

use core::fmt;

/// I2C Slave Error Types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Bus error occurred
    BusError,
    /// Arbitration lost
    ArbitrationLost,
    /// Timeout occurred
    Timeout,
    /// NACK received when expecting ACK
    Nack,
    /// Buffer overflow
    BufferOverflow,
    /// Buffer underflow
    BufferUnderflow,
    /// Invalid configuration
    InvalidConfig,
    /// Invalid address
    InvalidAddress,
    /// Operation not supported
    NotSupported,
    /// Transaction incomplete
    Incomplete,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::BusError => write!(f, "I2C bus error"),
            Error::ArbitrationLost => write!(f, "Arbitration lost"),
            Error::Timeout => write!(f, "Timeout occurred"),
            Error::Nack => write!(f, "NACK received"),
            Error::BufferOverflow => write!(f, "Buffer overflow"),
            Error::BufferUnderflow => write!(f, "Buffer underflow"),
            Error::InvalidConfig => write!(f, "Invalid configuration"),
            Error::InvalidAddress => write!(f, "Invalid address"),
            Error::NotSupported => write!(f, "Operation not supported"),
            Error::Incomplete => write!(f, "Transaction incomplete"),
        }
    }
}

/// Result type for I2C slave operations
pub type Result<T> = core::result::Result<T, Error>;
