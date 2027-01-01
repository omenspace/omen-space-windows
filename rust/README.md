# OMEN Space Rust port

This crate starts the Windows migration with read-only board detection, the
110 built-in profiles from the C# database, and pure step fan-curve evaluation.
It also includes four-zone RGB frame generation and live Windows CPU and RAM
sampling.
On Windows the diagnostics command queries the same Win32_BaseBoard class as
the current app through PowerShell CIM. The profile output describes the
built-in database and is not a live probe of individual controls.

From the repository root, with a Rust toolchain:

```powershell
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --
cargo run --manifest-path rust/Cargo.toml -- --board-id 8D3F
cargo run --manifest-path rust/Cargo.toml -- --system
```

Automatic board detection requires Windows. An explicit board ID supports
offline lookups on other platforms. The diagnostics command makes no hardware
changes and does not fetch remote profile overrides.

## Remaining work for feature parity

- Port remote profile overrides, settings, presets, and app profiles with
  compatibility for existing settings files.
- Port the Windows worker, telemetry and sensor backends, and UI communication.
- Port HP fan and power controls, GPU switching, and keyboard lighting.
  Compare capabilities and behavior with the current app on supported hardware
  before enabling writes. Check thermal protection and suspend/resume behavior.
  The Rust lighting effects currently produce RGB values without sending them to
  a keyboard.
- Rebuild the desktop UI, localization, and Windows installer. Verify the
  supported Windows versions and hardware combinations before replacing the
  current application.
