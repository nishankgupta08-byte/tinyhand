# Arch Linux build

Install the toolchain and desktop development libraries:

```sh
sudo pacman -S --needed base-devel git rust cargo pkgconf wayland wayland-protocols   libxkbcommon libx11 libxrandr libxi libxcursor libxinerama libxfixes mesa
git clone https://github.com/nishankgupta08-byte/tinyhand.git
cd tinyhand/rust
cargo build --release
cargo test
cargo run --release
```

The Rust preview detects X11 vs Wayland. Global input hooks and reliable click-through are not implemented yet. Wayland behavior is compositor-dependent by design. An AUR PKGBUILD will be added after package smoke tests.
