//! I2C Slave Configuration

use crate::AddressMode;

/// I2C Slave Configuration
#[derive(Debug, Clone, Copy)]
pub struct I2cSlaveConfig {
    /// Slave address (7-bit or 10-bit)
    pub slave_address: u16,
    /// Addressing mode
    pub address_mode: AddressMode,
    /// Timeout in clock cycles
    pub timeout: u32,
    /// Enable general call (address 0x00)
    pub general_call: bool,
    /// RX buffer size
    pub rx_buffer_size: usize,
    /// TX buffer size
    pub tx_buffer_size: usize,
    /// Enable clock stretching
    pub clock_stretching: bool,
}

impl Default for I2cSlaveConfig {
    fn default() -> Self {
        Self {
            slave_address: 0x55,
            address_mode: AddressMode::SevenBit,
            timeout: 50000,
            general_call: false,
            rx_buffer_size: 128,
            tx_buffer_size: 128,
            clock_stretching: true,
        }
    }
}

impl I2cSlaveConfig {
    /// Create a new I2C slave configuration with default values
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the slave address (7-bit: 0x00-0x7F, 10-bit: 0x000-0x3FF)
    pub fn with_slave_address(mut self, address: u16) -> Self {
        self.slave_address = address;
        if address > 0x7F {
            self.address_mode = AddressMode::TenBit;
        } else {
            self.address_mode = AddressMode::SevenBit;
        }
        self
    }

    /// Set the addressing mode explicitly
    pub fn with_address_mode(mut self, mode: AddressMode) -> Self {
        self.address_mode = mode;
        self
    }

    /// Set the timeout in clock cycles
    pub fn with_timeout(mut self, timeout: u32) -> Self {
        self.timeout = timeout;
        self
    }

    /// Enable or disable general call
    pub fn with_general_call(mut self, enable: bool) -> Self {
        self.general_call = enable;
        self
    }

    /// Set RX buffer size
    pub fn with_rx_buffer_size(mut self, size: usize) -> Self {
        self.rx_buffer_size = size.min(crate::MAX_BUFFER_SIZE);
        self
    }

    /// Set TX buffer size
    pub fn with_tx_buffer_size(mut self, size: usize) -> Self {
        self.tx_buffer_size = size.min(crate::MAX_BUFFER_SIZE);
        self
    }

    /// Enable or disable clock stretching
    pub fn with_clock_stretching(mut self, enable: bool) -> Self {
        self.clock_stretching = enable;
        self
    }
}
