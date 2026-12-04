# TinyHand Rust desktop port

This crate is the cross-platform Rust implementation track. The existing Swift/AppKit app at the repository root remains untouched and is still the macOS production implementation.

## Current status

The Rust preview provides a transparent, borderless, always-on-top fullscreen surface, an egui drawing canvas, pointer-style selection, a toolbar, settings persistence, and platform/session detection.

This is not yet feature parity with the Swift app. Native click-through, system-wide input taps, global hotkeys, hand asset rendering, sound playback, launch-at-login, automation URL registration, and update delivery still require OS-specific adapters. Do not describe those as implemented until integration tests pass.

### Linux
- X11 is the primary target for full input hooks and click-through.
- Wayland support is capability-based and compositor-specific. No security bypasses.

### Windows
The Windows backend is reserved for native layered-window styles, global shortcuts, input routing, and installer packaging.

## Build

Install Rust stable and native development dependencies, then run:

```sh
cd rust
cargo build --release
cargo test
cargo run --release
```

The existing Swift package and workflows remain the macOS release path.
