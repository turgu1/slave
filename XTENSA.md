# Xtensa Targets Setup

For ESP32, ESP32-S2, and ESP32-S3 (Xtensa architecture), you need to install the Xtensa LLVM fork.

## Installation

The easiest way is using `espup`:

```bash
cargo install espup
espup install
. $HOME/export-esp.sh
```

This will install:
- Xtensa Rust compiler
- Xtensa LLVM
- Xtensa targets for rustc

## Manual Installation

Alternatively, follow the esp-rs book:
https://docs.esp-rs.org/book/installation/index.html

## Building for Xtensa

After installation, you can build for Xtensa targets:

### ESP32:
```bash
cargo build --release --features esp32 --target xtensa-esp32-none-elf
```

### ESP32-S2:
```bash
cargo build --release --features esp32s2 --target xtensa-esp32s2-none-elf
```

### ESP32-S3:
```bash
cargo build --release --features esp32s3 --target xtensa-esp32s3-none-elf
```

## RISC-V Targets (No Special Setup)

For ESP32-C2, ESP32-C3, ESP32-C6, and ESP32-H2, no special installation is needed.
These use standard Rust RISC-V targets:

```bash
rustup target add riscv32imc-unknown-none-elf
rustup target add riscv32imac-unknown-none-elf
```

### ESP32-C3:
```bash
cargo build --release --features esp32c3 --target riscv32imc-unknown-none-elf
```

### ESP32-C6:
```bash
cargo build --release --features esp32c6 --target riscv32imac-unknown-none-elf
```

## Troubleshooting

**Error: target 'xtensa-*' not found**
- Run `espup install` and source the export file
- Verify `$HOME/export-esp.sh` exists
- Try: `. $HOME/export-esp.sh` before building

**Error: components unavailable for nightly**
- Use `espup install` instead of manual rustup installation
- The esp-rs toolchain is separate from standard Rust nightlies

**Which chip should I use?**
- **New projects**: Use ESP32-C3 or ESP32-C6 (RISC-V, easier setup)
- **Need WiFi + Bluetooth**: ESP32-C3, ESP32-S3, ESP32
- **Low power**: ESP32-C6, ESP32-H2
- **Existing ESP32 hardware**: Use the matching variant
