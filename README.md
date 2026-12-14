# SoulForge

SoulForge aims to rebuild existing programs in Rust while preserving their
behavior and improving memory management. The first target is a Python
command-line program on Windows. The team plans to compare the original and
rebuilt programs on the same inputs before exporting the Rust project.

**Current status** — The CLI creates a local workspace. Import, analysis,
Rust generation, behavioral comparison and export are planned.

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

## Working on SoulForge

- [Foundation checklist](TODO.md) tracks owners and acceptance criteria.
- [Akshay's Day 2 brief](agent.md) explains the first shared job manifest.
- [Agent instructions](AGENTS.md) cover code boundaries and verification.
- [Contributing](CONTRIBUTING.md) covers branches, checks and reviews.
- [Workspace design](docs/adr/0001-workspace.md) explains why initialization
  refuses existing paths.
- [Security](SECURITY.md) covers trusted inputs and private reporting.

The repository is public. The team has yet to select a license.
