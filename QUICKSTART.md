# Quick Start Guide

Get up and running with ESP32 I2C slave in 5 minutes!

## 1. Hardware Setup

Connect your ESP32 to an I2C master device:

```
ESP32 (Slave)          Master Device
-----------------      -----------------
GPIO4 (SDA) ←-------→  SDA (with 4.7kΩ pull-up to 3.3V)
GPIO5 (SCL) ←-------→  SCL (with 4.7kΩ pull-up to 3.3V)
GND         ←-------→  GND
```

## 2. Install Dependencies

```bash
# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install ESP32 Rust toolchain
cargo install espup
espup install

# Source the environment (add to ~/.bashrc for persistence)
. $HOME/export-esp.sh

# Install flashing tool
cargo install espflash
```

## 3. Clone or Create Project

If starting from this crate:
```bash
cd /home/turgu1/Dev/slave
```

If adding to your project:
```toml
[dependencies]
esp32-i2c-slave = { path = "../slave", features = ["esp32c3"] }
```

## 4. Build and Flash

For ESP32-C3:
```bash
cargo run --release --features esp32c3 --example basic_slave
```

For ESP32-C6:
```bash
cargo run --release --features esp32c6 --example basic_slave
```

## 5. Test Communication

### Using i2c-tools on Linux:
```bash
# Detect the slave
i2cdetect -y 1

# Write 3 bytes to slave
i2cset -y 1 0x55 0x01 0x02 0x03 i

# Read 3 bytes from slave
i2cget -y 1 0x55 3
```

### Using Python:
```python
import smbus
bus = smbus.SMBus(1)

# Write to slave
bus.write_i2c_block_data(0x55, 0x00, [1, 2, 3])

# Read from slave (should echo back [1, 2, 3])
data = bus.read_i2c_block_data(0x55, 0x00, 3)
print(data)  # Output: [1, 2, 3]
```

## 6. Monitor Output

The examples include serial output. Monitor with:
```bash
espflash monitor
```

You should see:
```
ESP32 I2C Slave Example
Slave address: 0x55
I2C Slave initialized and ready
Data available: 3 bytes
Received 3 bytes: [1, 2, 3]
Echoed data to TX buffer
```

## Next Steps

- Check out `examples/register_interface.rs` for a more advanced example
- Read `BUILDING.md` for detailed build instructions
- See `README.md` for full API documentation
- Adjust GPIO pins in examples if needed for your board

## Common Issues

**"Device not found at 0x55"**
- Check wire connections
- Verify pull-up resistors (4.7kΩ on SDA and SCL)
- Ensure slave code is running (check serial output)

**"Build failed: target not found"**
- Run `. $HOME/export-esp.sh` to load ESP environment
- Install the correct target: `rustup target add riscv32imc-unknown-none-elf`

**"No serial output"**
- Press the reset button on your ESP32
- Check USB cable and connection
- Try: `espflash monitor /dev/ttyUSB0` (adjust port)

## Support

For issues and questions:
- Check the `BUILDING.md` troubleshooting section
- Review esp-hal documentation: https://docs.esp-rs.org/
- Open an issue on the repository
