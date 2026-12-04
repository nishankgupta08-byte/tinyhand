# TinyHand Rust desktop port

This crate is the cross-platform Rust implementation track. The existing Swift/AppKit app at the repository root remains untouched and is still the macOS production implementation.

## Current status

The Rust preview provides a borderless, transparent, always-on-top **900 × 600 window**, an egui drawing canvas, pointer-style selection, an in-app toolbar, settings persistence, and platform/session detection. Drawing supports undo, clear, adjustable pen width, and keyboard shortcuts.

This is not yet feature parity with the Swift app. The Rust window currently receives pointer input inside its own bounds; it is not a desktop-wide click-through overlay. Native click-through, system-wide input taps, global hotkeys, hand asset rendering, sound playback, launch-at-login, automation URL registration, and update delivery still require OS-specific adapters. Do not describe those as implemented until integration tests pass.

### Linux
- X11 is the primary target for future native input and click-through integration.
- Wayland support is capability-based and compositor-specific. No security bypasses.
- On Wayland, the compositor controls global input and overlay permissions.

### Windows
The Windows backend is reserved for native layered-window styles, global shortcuts, input routing, and installer packaging.

## Build

Install Rust stable and the platform GUI development dependencies, then run:

```sh
cd rust
cargo fmt --all -- --check
cargo test --all-targets
cargo run --release
```

The existing Swift package and workflows remain the macOS release path.
