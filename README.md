# nothingctl UI

A native desktop interface for [`FormalSnake/nothingctl`](https://github.com/FormalSnake/nothingctl), built in **Rust** with **GPUI** (`0.3.0`). Designed with a dark, minimalist aesthetic inspired by Nothing OS to manage Nothing and CMF audio devices on Linux (Wayland / X11).

## Features

- **Real-time `nothingctl watch` streaming**: Listens to device state updates over JSON lines and sends control commands directly to `stdin` (with automatic fallback to `nothingctl set` + `status --json`).
- **Interactive Demo / Mock Mode**: Explore and test the full interface with simulated `Nothing Ear (2)`, `Nothing Ear (a)`, and `CMF Buds Pro 2` devices (`--demo` or via the `LIVE | DEMO` switch in the header).
- **Battery Monitoring**: Left, Right, and Case battery percentages (or single battery for headphones/neckbands), charging indicators, and low-battery warnings.
- **Noise Control (ANC)**: Switch between Off, Transparency, and ANC intensity levels (`Low`, `Mid`, `High`, `Adaptive`).
- **Equalizer & 3-Band Custom EQ**: Switch between device presets (`Balanced`, `Voice`, `Treble`, `Bass`, `Custom`, etc.) and adjust custom `Bass`, `Mid`, and `Treble` sliders from `-6` to `+6` dB.
- **Audio & Device Controls**: Ultra Bass (`Off` / `1..5`), Spatial Audio (`Off`, `Fixed`, `Concert`, `Theatre`), Low Latency Mode, In-Ear Detection, Personalized Sound, and Microphone Mode.
- **Multilingual UI (FR / EN)**: Auto-detects the system locale, lets you switch live via the `FR | EN` toggle in the header (persisted to `$XDG_CONFIG_HOME/nothingctl-ui/lang`), or override via `--lang <fr|en>`.

## Prerequisites

### 1. Install `nothingctl` (for Live mode)

```bash
cargo install --git https://github.com/FormalSnake/nothingctl
```

Make sure your Nothing/CMF device is paired via Bluetooth (`bluetoothctl` or your desktop settings).

### 2. Linux System Libraries (for GPUI)

- **Arch Linux**:
  ```bash
  sudo pacman -S vulkan-icd-loader mesa base-devel openssl pkgconf fontconfig freetype2 libxcb libxkbcommon wayland libxcursor libxi
  ```
- **Debian / Ubuntu**:
  ```bash
  sudo apt install libvulkan1 mesa-vulkan-drivers build-essential libssl-dev pkg-config libfontconfig1-dev libfreetype6-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libwayland-dev libxcursor-dev libxi-dev
  ```
- **Fedora**:
  ```bash
  sudo dnf install vulkan-loader mesa-vulkan-drivers fontconfig-devel freetype-devel libxcb-devel libxkbcommon-devel wayland-devel libXcursor-devel libXi-devel openssl-devel
  ```

## Usage

```bash
# Build and run (auto-connects in Live mode if `nothingctl` is found)
cargo run --release

# Start directly in Demo mode without hardware
cargo run -- --demo

# Target a specific paired device, language, or custom nothingctl binary path
cargo run -- --device "Nothing Ear (2)" --lang fr --bin /path/to/nothingctl

# Print CLI options
cargo run -- --help
```

## Desktop Integration

An application icon (`assets/icon.png`) and a `.desktop` entry (`assets/nothingctl-ui.desktop`) are included. To install them for your Linux desktop launcher after building (`cargo build --release`):

```bash
install -Dm755 target/release/nothingctl-ui ~/.local/bin/nothingctl-ui
install -Dm644 assets/icon.png ~/.local/share/icons/hicolor/256x256/apps/nothingctl-ui.png
install -Dm644 assets/nothingctl-ui.desktop ~/.local/share/applications/nothingctl-ui.desktop
```

## Architecture

- `src/main.rs` — CLI argument parsing (`--demo`, `--device`, `--bin`, `--lang`, `--help`) and GPUI window initialization.
- `src/i18n.rs` — French and English localization, system locale detection, and saved preference persistence.
- `src/model.rs` — Domain structs, `SetCommand` serialization, resilient JSON/`list` parsers, and Demo device presets.
- `src/backend.rs` — Background worker thread managing `nothingctl list`, `nothingctl watch`, `nothingctl set`, `status --json`, and Demo mode simulation.
- `src/theme.rs` — Nothing-inspired dark palette and reusable GPUI styling helpers.
- `src/ui.rs` — `NothingApp` root view, custom titlebar with window controls, and reactive GPUI component rendering.
- `assets/` — Vector source (`icon.svg`), rendered application icon (`icon.png`), and Linux desktop entry (`nothingctl-ui.desktop`).

## License

MIT — see [LICENSE](LICENSE).
