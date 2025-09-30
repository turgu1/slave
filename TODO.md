# TODO - Future Development

## High Priority

- [ ] Create working examples for each chip variant with actual GPIO initialization
- [ ] Test with real hardware for at least one chip (ESP32-C3 recommended)
- [ ] Implement proper interrupt handler registration
- [ ] Add comprehensive unit tests
- [ ] Resolve ESP32-C6 build issues (esp-hal related)

## Medium Priority

- [ ] Add DMA support where hardware supports it
- [ ] Implement async/await API using embassy
- [ ] Add support for 10-bit addressing (currently prepared but not fully implemented)
- [ ] Optimize buffer management for better performance
- [ ] Add examples for common I2C slave protocols (SMBus, PMBus, etc.)

## Low Priority

- [ ] Mark unused register constants with `#[allow(dead_code)]` to reduce warnings
- [ ] Add benign benchmarks
- [ ] Create integration tests with I2C master devices
- [ ] Add support for multi-master scenarios
- [ ] Implement clock stretching duration configuration
- [ ] Add statistics (transaction counts, error rates, etc.)

## Documentation

- [ ] Add detailed API documentation with examples
- [ ] Create video tutorial or detailed blog post
- [ ] Add diagrams showing typical usage patterns
- [ ] Document all register bits and their effects
- [ ] Create troubleshooting guide based on common issues

## Testing

- [ ] Test with different I2C masters (Arduino, Raspberry Pi, etc.)
- [ ] Test clock speeds (100kHz, 400kHz, 1MHz)
- [ ] Test with varying pull-up resistor values
- [ ] Stress test with continuous high-speed transactions
- [ ] Test error recovery mechanisms

## Compatibility

- [ ] Verify compatibility with different esp-hal versions
- [ ] Test on all supported ESP32 variants
- [ ] Ensure compatibility with no_std environments
- [ ] Test with different Rust toolchain versions

## Code Quality

- [ ] Run clippy and fix all warnings
- [ ] Add CI/CD pipeline (GitHub Actions)
- [ ] Set up automatic documentation generation
- [ ] Add code coverage reporting
- [ ] Implement proper error handling throughout

## Community

- [ ] Publish to crates.io
- [ ] Create detailed CONTRIBUTING.md
- [ ] Set up issue templates
- [ ] Add CODE_OF_CONDUCT.md
- [ ] Create discussion forum or Discord channel

---

**Note**: Items can be checked off as they are completed. New items can be added as needed.

Last updated: September 30, 2025
