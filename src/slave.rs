//! I2C Slave implementation

use crate::{
    config::I2cSlaveConfig,
    error::{Error, Result},
    registers::{self, I2cRegisters},
    AddressMode, SlaveEvent, MAX_BUFFER_SIZE,
};
use core::cell::RefCell;
use core::marker::PhantomData;
use critical_section::Mutex;

/// I2C Slave buffer
struct SlaveBuffer {
    data: [u8; MAX_BUFFER_SIZE],
    write_pos: usize,
    read_pos: usize,
    len: usize,
}

impl SlaveBuffer {
    const fn new() -> Self {
        Self {
            data: [0u8; MAX_BUFFER_SIZE],
            write_pos: 0,
            read_pos: 0,
            len: 0,
        }
    }

    fn clear(&mut self) {
        self.write_pos = 0;
        self.read_pos = 0;
        self.len = 0;
    }

    fn push(&mut self, byte: u8) -> Result<()> {
        if self.len >= MAX_BUFFER_SIZE {
            return Err(Error::BufferOverflow);
        }
        self.data[self.write_pos] = byte;
        self.write_pos = (self.write_pos + 1) % MAX_BUFFER_SIZE;
        self.len += 1;
        Ok(())
    }

    fn pop(&mut self) -> Result<u8> {
        if self.len == 0 {
            return Err(Error::BufferUnderflow);
        }
        let byte = self.data[self.read_pos];
        self.read_pos = (self.read_pos + 1) % MAX_BUFFER_SIZE;
        self.len -= 1;
        Ok(byte)
    }

    fn available(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn is_full(&self) -> bool {
        self.len >= MAX_BUFFER_SIZE
    }

    fn as_slice(&self) -> &[u8] {
        if self.read_pos + self.len <= MAX_BUFFER_SIZE {
            &self.data[self.read_pos..self.read_pos + self.len]
        } else {
            &self.data[self.read_pos..MAX_BUFFER_SIZE]
        }
    }
}

/// Internal state for I2C slave
struct SlaveState {
    rx_buffer: SlaveBuffer,
    tx_buffer: SlaveBuffer,
    last_event: Option<SlaveEvent>,
}

impl SlaveState {
    const fn new() -> Self {
        Self {
            rx_buffer: SlaveBuffer::new(),
            tx_buffer: SlaveBuffer::new(),
            last_event: None,
        }
    }
}

/// I2C Slave Driver
pub struct I2cSlave<'d, T> {
    registers: I2cRegisters,
    config: I2cSlaveConfig,
    state: Mutex<RefCell<SlaveState>>,
    _phantom: PhantomData<&'d T>,
}

impl<'d, T> I2cSlave<'d, T> {
    /// Create a new I2C slave instance
    ///
    /// # Arguments
    /// * `_peripheral` - I2C peripheral (consumed for ownership)
    /// * `_sda` - SDA pin
    /// * `_scl` - SCL pin
    /// * `config` - I2C slave configuration
    ///
    /// # Note
    /// In a real implementation, this would configure the GPIO pins and peripheral.
    /// This is a template showing the structure.
    pub fn new(
        _peripheral: T,
        _sda: impl embedded_hal::digital::InputPin + embedded_hal::digital::OutputPin,
        _scl: impl embedded_hal::digital::InputPin + embedded_hal::digital::OutputPin,
        config: I2cSlaveConfig,
    ) -> Self {
        // Validate configuration
        if let AddressMode::SevenBit = config.address_mode {
            assert!(
                config.slave_address <= 0x7F,
                "7-bit address must be <= 0x7F"
            );
        } else {
            assert!(
                config.slave_address <= 0x3FF,
                "10-bit address must be <= 0x3FF"
            );
        }

        // Create register accessor
        // Note: In real implementation, determine base address from peripheral type
        #[cfg(any(
            feature = "esp32",
            feature = "esp32c3",
            feature = "esp32c6",
            feature = "esp32h2",
            feature = "esp32s2",
            feature = "esp32s3"
        ))]
        let registers = unsafe { I2cRegisters::new(registers::I2C0_BASE) };

        #[cfg(not(any(
            feature = "esp32",
            feature = "esp32c3",
            feature = "esp32c6",
            feature = "esp32h2",
            feature = "esp32s2",
            feature = "esp32s3"
        )))]
        let registers = unsafe { I2cRegisters::new(0x60013000) }; // Default fallback

        let mut slave = Self {
            registers,
            config,
            state: Mutex::new(RefCell::new(SlaveState::new())),
            _phantom: PhantomData,
        };

        slave.initialize();
        slave
    }

    /// Initialize the I2C slave peripheral
    fn initialize(&mut self) {
        // Reset FIFOs
        self.registers.set_bits(
            registers::offset::FIFO_CONF,
            registers::fifo_conf::RX_FIFO_RST | registers::fifo_conf::TX_FIFO_RST,
        );
        self.registers.clear_bits(
            registers::offset::FIFO_CONF,
            registers::fifo_conf::RX_FIFO_RST | registers::fifo_conf::TX_FIFO_RST,
        );

        // Set slave address
        let addr = if self.config.address_mode == AddressMode::SevenBit {
            self.config.slave_address & 0x7F
        } else {
            self.config.slave_address & 0x3FF
        };
        self.registers
            .write(registers::offset::SLAVE_ADDR, addr as u32);

        // Configure as slave mode (clear MS_MODE bit)
        self.registers
            .clear_bits(registers::offset::CTR, registers::ctr::MS_MODE);

        // Enable clock stretching if configured
        if self.config.clock_stretching {
            self.registers
                .set_bits(registers::offset::CTR, registers::ctr::SDA_FORCE_OUT);
        }

        // Set timeout
        self.registers
            .write(registers::offset::TO, self.config.timeout);

        // Configure FIFO thresholds
        let fifo_conf = (8 << 0) | (8 << 5); // RX and TX watermark thresholds
        self.registers
            .write(registers::offset::FIFO_CONF, fifo_conf);

        // Enable interrupts
        let int_enable = registers::int::RXFIFO_WM
            | registers::int::TRANS_COMPLETE
            | registers::int::ARBITRATION_LOST
            | registers::int::TIME_OUT
            | registers::int::NACK
            | registers::int::END_DETECT;

        if self.config.general_call {
            self.registers.set_bits(
                registers::offset::INT_ENA,
                int_enable | registers::int::GENERAL_CALL,
            );
        } else {
            self.registers
                .set_bits(registers::offset::INT_ENA, int_enable);
        }

        // Enable the peripheral
        self.registers
            .set_bits(registers::offset::CTR, registers::ctr::CLK_EN);
    }

    /// Check if data is available to read
    pub fn available(&self) -> usize {
        critical_section::with(|cs| {
            let state = self.state.borrow_ref(cs);
            state.rx_buffer.available()
        })
    }

    /// Read a single byte from the receive buffer
    pub fn read_byte(&mut self) -> Result<u8> {
        critical_section::with(|cs| {
            let mut state = self.state.borrow_ref_mut(cs);
            state.rx_buffer.pop()
        })
    }

    /// Read multiple bytes from the receive buffer into the provided buffer
    /// Returns the number of bytes read
    pub fn read_bytes(&mut self, buffer: &mut [u8]) -> usize {
        critical_section::with(|cs| {
            let mut state = self.state.borrow_ref_mut(cs);
            let available = state.rx_buffer.available().min(buffer.len());
            for i in 0..available {
                if let Ok(byte) = state.rx_buffer.pop() {
                    buffer[i] = byte;
                } else {
                    return i;
                }
            }
            available
        })
    }

    /// Write a single byte to the transmit buffer
    pub fn write_byte(&mut self, byte: u8) -> Result<()> {
        critical_section::with(|cs| {
            let mut state = self.state.borrow_ref_mut(cs);
            state.tx_buffer.push(byte)
        })
    }

    /// Write multiple bytes to the transmit buffer
    pub fn write_bytes(&mut self, bytes: &[u8]) -> Result<usize> {
        critical_section::with(|cs| {
            let mut state = self.state.borrow_ref_mut(cs);
            let mut count = 0;
            for &byte in bytes {
                if state.tx_buffer.push(byte).is_ok() {
                    count += 1;
                } else {
                    break;
                }
            }
            Ok(count)
        })
    }

    /// Clear the receive buffer
    pub fn clear_rx_buffer(&mut self) {
        critical_section::with(|cs| {
            let mut state = self.state.borrow_ref_mut(cs);
            state.rx_buffer.clear();
        });
    }

    /// Clear the transmit buffer
    pub fn clear_tx_buffer(&mut self) {
        critical_section::with(|cs| {
            let mut state = self.state.borrow_ref_mut(cs);
            state.tx_buffer.clear();
        });
    }

    /// Get the last slave event
    pub fn last_event(&self) -> Option<SlaveEvent> {
        critical_section::with(|cs| {
            let state = self.state.borrow_ref(cs);
            state.last_event
        })
    }

    /// Handle I2C slave interrupt (should be called from interrupt handler)
    pub fn handle_interrupt(&mut self) {
        let int_status = self.registers.read(registers::offset::INT_STATUS);

        // Clear all interrupts
        self.registers.write(registers::offset::INT_CLR, int_status);

        critical_section::with(|cs| {
            let mut state = self.state.borrow_ref_mut(cs);

            // Handle RX FIFO watermark
            if int_status & registers::int::RXFIFO_WM != 0 {
                while let Ok(byte) = self.read_fifo() {
                    let _ = state.rx_buffer.push(byte);
                }
                state.last_event = Some(SlaveEvent::WriteReceived);
            }

            // Handle transaction complete
            if int_status & registers::int::TRANS_COMPLETE != 0 {
                state.last_event = Some(SlaveEvent::TransactionComplete);
            }

            // Handle errors
            if int_status
                & (registers::int::ARBITRATION_LOST
                    | registers::int::TIME_OUT
                    | registers::int::NACK)
                != 0
            {
                state.last_event = Some(SlaveEvent::Error);
            }

            // Handle TX request (master reading from slave)
            if int_status & registers::int::TXFIFO_WM != 0 {
                // Fill TX FIFO from buffer
                while !state.tx_buffer.is_empty() {
                    if let Ok(byte) = state.tx_buffer.pop() {
                        if self.write_fifo(byte).is_err() {
                            break;
                        }
                    }
                }
                state.last_event = Some(SlaveEvent::ReadRequested);
            }
        });
    }

    /// Read a byte from hardware FIFO
    fn read_fifo(&self) -> Result<u8> {
        let status = self.registers.read(registers::offset::SR);
        let rx_count = ((status & registers::sr::RXFIFO_CNT) >> 8) as usize;

        if rx_count > 0 {
            Ok((self.registers.read(registers::offset::DATA) & 0xFF) as u8)
        } else {
            Err(Error::BufferUnderflow)
        }
    }

    /// Write a byte to hardware FIFO
    fn write_fifo(&self, byte: u8) -> Result<()> {
        let status = self.registers.read(registers::offset::SR);
        let tx_count = ((status & registers::sr::TXFIFO_CNT) >> 18) as usize;

        if tx_count < 32 {
            // FIFO has space
            self.registers.write(registers::offset::DATA, byte as u32);
            Ok(())
        } else {
            Err(Error::BufferOverflow)
        }
    }

    /// Get the configured slave address
    pub fn address(&self) -> u16 {
        self.config.slave_address
    }

    /// Check if the slave is currently busy
    pub fn is_busy(&self) -> bool {
        let status = self.registers.read(registers::offset::SR);
        status & registers::sr::BUS_BUSY != 0
    }

    /// Reset the I2C slave peripheral
    pub fn reset(&mut self) {
        self.registers
            .set_bits(registers::offset::CTR, registers::ctr::FSM_RST);
        self.registers
            .clear_bits(registers::offset::CTR, registers::ctr::FSM_RST);

        self.clear_rx_buffer();
        self.clear_tx_buffer();
        self.initialize();
    }
}

// Implement Drop to properly clean up
impl<'d, T> Drop for I2cSlave<'d, T> {
    fn drop(&mut self) {
        // Disable interrupts
        self.registers.write(registers::offset::INT_ENA, 0);

        // Disable peripheral
        self.registers
            .clear_bits(registers::offset::CTR, registers::ctr::CLK_EN);
    }
}
