# Embassy ESP32 LED blink

A minimal async Rust project for the common ESP32 DevKit V1.0. It toggles the
onboard LED on GPIO2 every 500 ms using Embassy's timer and the `esp-hal`
runtime. The project sets the ESP32 chip minimum revision to 1.0 (100) to allow
flashing older silicon; `esp-hal` defaults to revision 3.0. This override
lowers the HAL's revision guard and does not guarantee every HAL feature works
on earlier silicon; it is intended here for the simple GPIO/timer blink.

Other manufacturers' revision 1.0 boards may use a different LED pin or have no
onboard LED; check the board schematic and change `GPIO2` in `src/main.rs` if
needed. You can also connect an LED and suitable series resistor between GPIO2
and GND.

## Setup

Install the ESP Rust toolchain and flash utility:

```powershell
cargo install espflash
cargo install espup
espup install --targets esp32
```

On Windows, `espup` adds its environment variables automatically; open a new
PowerShell session after installation. Connect the board over USB.

## Build and flash

```powershell
cargo run --release
```

The Cargo runner flashes the firmware and opens the serial monitor.
