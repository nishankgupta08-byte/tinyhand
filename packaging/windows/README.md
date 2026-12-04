# Windows 10/11 build

1. Install stable Rust using rustup.
2. Install Visual Studio Build Tools with the Desktop development with C++ workload.
3. Open PowerShell in the repository's rust directory.
4. Run:

```powershell
cargo build --release
cargo test
cargo run --release
```

Native layered-window styles, global shortcuts, and MSI/MSIX packaging remain planned integration work. Do not distribute this preview as feature-complete.
