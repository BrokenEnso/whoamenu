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

## Publishing a GitHub release

After merging the workflow into `main`, push a new version tag starting with
`v` on a commit reachable from `main`. For example, replace `vX.Y.Z` with
the new version before running these commands.

```bash
git fetch origin main
git tag -a vX.Y.Z origin/main -m "Release vX.Y.Z"
git push origin refs/tags/vX.Y.Z
```

**Pushing the tag publishes a release automatically.** You can also publish
a release from GitHub using a new `v` tag on `main`. The workflow runs the
tests on Windows and attaches two files to the release.

- `whoamenu.exe` is the standalone Windows x64 executable.
- `whoamenu-source.zip` contains all tracked files from the tagged commit,
  including the Rust sources, Cargo.lock, build scripts, and examples.
  It excludes Git history, build outputs, and downloaded dependencies.

GitHub also lists its own source archives. Rerunning the workflow updates
the two named assets on an existing release and preserves its release notes.
