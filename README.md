# Mothercore

**Mothercore v0.3.6** is a native Windows runtime and compatibility layer for running
supported console titles on Direct3D 12. It includes an embedded launcher, the Cyber-Glass
overlay, and a shared settings workflow.

## Quick Note

Mothercore is source-code only. No third-party binaries, assets, or copyrighted content are
included in this repository. You must supply your own legally obtained game files and any
required runtime dependencies.

## Quick Start

- Launch `mothercore-launcher.exe` from the release folder.
- Select your own game folder when the launcher asks.
- Choose a console profile and adjust display, upscaler, and quality settings.
- Optional: preload shaders and review the dependency report before playing.
- Start the game, then press **F10** in game for the overlay and settings.

## Requirements

- Windows 10 or Windows 11, 64-bit.
- A Direct3D 12-capable GPU with a current driver.
- Your own legally obtained game files (not included).
- The release package's launcher and runtime executables.

## Highlights in v0.3.6

- Embedded launcher with profile, display, input, and shader preload controls.
- Shared `settings.ini` workflow across the launcher, runtime, and F10 overlay.
- Cyber-Glass overlay with Full, Wide, and Small styles plus live telemetry.
- Gate-safe performance work, telemetry counters, and clearer diagnostics.
- Headless shader preload with live progress and safe cancellation.
- Linux launch scripts and documentation under `linux/`.

## Docs Index

- [Environment Variables](docs/environment-variables.md)
- [Controls and Input](docs/controls-and-input.md)
- [Linux Support](docs/linux.md)
- [Troubleshooting and Crashes](docs/troubleshooting-and-crashes.md)
- [Frame Generation](docs/frame-generation.md)
- [Weather](docs/weather.md)

## Diagnostics

- Check the launcher's configured data folder for logs after a failed start.
- Review [Troubleshooting and Crashes](docs/troubleshooting-and-crashes.md) before reporting a crash.
- Linux/Proton setup notes live in [Linux Support](docs/linux.md).

## Building from Source

```sh
cargo build --release --offline
```

## License

Mothercore is licensed under the GNU GPL v3. See [LICENSE](LICENSE) for the full license and
[NOTICE](NOTICE) for third-party attributions and notices.
