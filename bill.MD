# Building whoamenu

## Windows setup

Install Git for Windows, stable Rust through [rustup](https://rustup.rs/), and
Visual Studio Build Tools with the **Desktop development with C++** workload
and Windows SDK. Use the default MSVC Rust toolchain.

Open Git Bash in the repository root. Both builds use the versions in
`Cargo.lock`. Cargo downloads missing dependencies on the first build.

## Development build

Run the following command for a debug build with symbols and debug assertions.

```bash
./build.sh
```

`./build.sh dev` does the same thing. To try the launcher, run

```bash
printf '🚀 Launch\n👩🏽‍💻 Editor\n' | ./target/debug/whoamenu.exe
```

## Production build

Run the tests and build the optimized executable with the same Cargo release
profile used by the Windows release workflow.

```bash
cargo test --locked
./build.sh release
```

The executable is `target/release/whoamenu.exe`. The script only builds locally.
It does not publish a release.

## PowerShell on Windows

You can also run Cargo directly from the repository root. The output paths
are the same as in Git Bash.

| Build | Command |
| --- | --- |
| Development | `cargo build --locked` |
| Production | `cargo build --locked --release` |

## Cross-compiling from Linux or WSL

Install Rust through rustup and the x64 MinGW-w64 compiler. On Debian or
Ubuntu, run these setup commands once.

```bash
sudo apt install gcc-mingw-w64-x86-64
rustup target add x86_64-pc-windows-gnu
```

Use the same `./build.sh` and `./build.sh release` commands. On Linux the
script targets Windows x64, so the executables are under
`target/x86_64-pc-windows-gnu/debug/` and
`target/x86_64-pc-windows-gnu/release/`. Run them on Windows to test the GUI.
