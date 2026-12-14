# SoulForge

Windows-first Rust reconstruction project. The Day 1 CLI creates an empty local
workspace. Import, analysis, builds of generated code and export are still pending.

## Start locally

Use stable Rust with edition 2024 support, rustfmt and Clippy. On Windows use
the MSVC toolchain with Visual Studio C++ Build Tools and a Windows SDK.

```powershell
cargo build --workspace --locked
cargo run --locked -p soulforge -- --help
cargo run --locked -p soulforge -- init
```

The last command creates workspace/projects and workspace/artifacts. Pass a
different new directory after init to choose another location. Its parent must
exist. An existing destination is left unchanged and the command exits with code 1.
Keep workspaces outside version control. Only the default location is ignored here.

See [contributing](CONTRIBUTING.md) for local checks and
[the foundation decision](docs/adr/0001-workspace.md) for scope.
The repository is public. The team has yet to select a license.
