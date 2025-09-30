# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2025-09-30

### Added
- Initial implementation of I2C slave driver for ESP32 family
- Support for ESP32, ESP32-C2, ESP32-C3, ESP32-C6, ESP32-H2, ESP32-S2, ESP32-S3
- Configurable slave address (7-bit and 10-bit addressing)
- Interrupt-driven operation with event system
- Read/Write buffer management with circular buffers
- Clock stretching support
- Timeout configuration
- General call address support
- Two example implementations:
  - `basic_slave.rs` - Simple echo server
  - `register_interface.rs` - Register-based protocol implementation

### Technical Details
- Built with esp-hal 1.0.0-rc.0
- Uses esp-backtrace 0.14 and esp-println 0.11
- Requires Rust nightly-2024-11-01 or later
- Dual-licensed under MIT/Apache-2.0

### Dependencies
- esp-hal = "1.0.0-rc.0"
- embedded-hal = "1.0"
- critical-section = "1.1"

### Breaking Changes from esp-hal 0.x
- Migrated from `IO::new()` to `Io::new()`
- Changed from `ClockControl` to `esp_hal::init()`
- Updated from `peripherals.I2C0` to `system.i2c0`
- Replaced `TimerGroup` with `Delay` for timing operations
- Updated GPIO initialization API to match esp-hal 1.0.0-rc.0
