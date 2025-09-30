# Building and Testing Guide

This guide covers building and testing the ESP32 I2C slave driver crate.

## Prerequisites

1. **Install Rust and espup**:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   cargo install espup
   espup install
   ```

2. **Source the export file** (add to your shell rc file):
   ```bash
   . $HOME/export-esp.sh
   ```

3. **Install espflash**:
   ```bash
   cargo install espflash
   ```

## Building the Library

### For ESP32-C3 (RISC-V):
```bash
cargo build --release --features esp32c3 --target riscv32imc-unknown-none-elf
```

### For ESP32-C6 (RISC-V):
```bash
cargo build --release --features esp32c6 --target riscv32imac-unknown-none-elf
```

### For ESP32-S3 (Xtensa):
```bash
cargo build --release --features esp32s3 --target xtensa-esp32s3-none-elf
```

### For ESP32 (Xtensa):
```bash
cargo build --release --features esp32 --target xtensa-esp32-none-elf
```

## Running Examples

### Basic Slave Example (ESP32-C3):
```bash
cargo run --release --features esp32c3 --example basic_slave --target riscv32imc-unknown-none-elf
```

### Register Interface Example (ESP32-C3):
```bash
cargo run --release --features esp32c3 --example register_interface --target riscv32imc-unknown-none-elf
```

## Testing with I2C Master

You can test the I2C slave using:

1. **Another ESP32 as I2C Master**
2. **Arduino as I2C Master**
3. **Raspberry Pi as I2C Master**
4. **USB-to-I2C adapter**

### Example I2C Master Test (Python on Raspberry Pi):
```python
import smbus
import time

bus = smbus.SMBus(1)  # Use I2C bus 1
address = 0x55        # Slave address

# Write data to slave
data = [0x01, 0x02, 0x03]
bus.write_i2c_block_data(address, 0x00, data)

time.sleep(0.1)

# Read data from slave
received = bus.read_i2c_block_data(address, 0x00, 3)
print(f"Received: {received}")
```

### Example Arduino Master Test:
```cpp
#include <Wire.h>

void setup() {
  Wire.begin();
  Serial.begin(115200);
}

void loop() {
  // Write to slave
  Wire.beginTransmission(0x55);
  Wire.write(0x01);
  Wire.write(0x02);
  Wire.write(0x03);
  Wire.endTransmission();
  
  delay(100);
  
  // Read from slave
  Wire.requestFrom(0x55, 3);
  while(Wire.available()) {
    byte b = Wire.read();
    Serial.print(b, HEX);
    Serial.print(" ");
  }
  Serial.println();
  
  delay(1000);
}
```

## Hardware Connections

### ESP32-C3 Example:
- **SDA**: GPIO4 (pull-up resistor 4.7kΩ to 3.3V)
- **SCL**: GPIO5 (pull-up resistor 4.7kΩ to 3.3V)
- **GND**: Common ground with master

### Important Notes:
1. **Pull-up resistors** (4.7kΩ) are required on both SDA and SCL lines
2. All devices must share a **common ground**
3. Voltage levels must be compatible (typically 3.3V for ESP32)
4. Keep I2C wires short (< 1 meter recommended)
5. Lower pull-up resistor values (2.2kΩ) may be needed for higher speeds or longer wires

## Troubleshooting

### Build Errors:
- Ensure you've sourced the `export-esp.sh` file
- Verify the correct target is specified for your chip
- Check that the feature flag matches your chip (e.g., `esp32c3`)

### I2C Communication Issues:
- Verify pull-up resistors are installed
- Check wire connections
- Use an oscilloscope or logic analyzer to verify signals
- Ensure both devices are powered and share common ground
- Try reducing I2C clock speed on the master

### No Response from Slave:
- Verify the slave address matches (0x55 by default)
- Check that the slave code is running (monitor serial output)
- Ensure GPIO pins are correct for your board
- Test with `i2cdetect` on Linux: `i2cdetect -y 1`

## Documentation

Generate documentation:
```bash
cargo doc --features esp32c3 --open
```

## Contributing

When making changes:
1. Run `cargo fmt` to format code
2. Run `cargo clippy` to check for common issues
3. Test on at least one ESP32 variant
4. Update CHANGELOG.md with changes
