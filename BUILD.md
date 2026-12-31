# Building VoxPlume on Windows

## Install first

- [Rust](https://rustup.rs/) (latest stable)
- [Bun](https://bun.sh/)
- Visual Studio 2019 or 2022 Build Tools with C++ development
- [CMake](https://cmake.org/download/), on `PATH`
- [Vulkan SDK](https://vulkan.lunarg.com/sdk/home), then open a new terminal
  so `VULKAN_SDK` is set

## Run it

From the project folder:

```powershell
bun install
```

```powershell
bun tauri dev
```

## Make a release build

```powershell
bun run tauri build
```

## Check it

```powershell
bun run lint
```

```powershell
cargo test --manifest-path src-tauri/Cargo.toml
```

Tests marked "run by hand" need downloaded packs or an open window; their
comments say which.

macOS and Linux code is still in the project but has not been built or tried.
