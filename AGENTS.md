# SoulForge agent instructions

These instructions apply throughout the repository. Read [TODO.md](TODO.md)
for current priorities and [CONTRIBUTING.md](CONTRIBUTING.md) for ownership
and review requirements. Use [agent.md](agent.md) for the Day 2 contract task.

## Code boundaries

- Keep argument parsing, help text, console output and process exit codes in
  `crates/cli`. Put reusable workspace operations in `crates/core`.
- Use stable Rust, edition 2024. Inherit workspace lints in new crates. Keep
  unsafe code forbidden and use the root `Cargo.lock`.
- Preserve the `init` contract. The parent must exist. A successful call creates
  a new root with empty `projects` and `artifacts` directories. On a filesystem
  error, report the path on stderr and exit with code 1.
- Leave existing destinations untouched. During rollback, remove only empty
  directories created by that call. Cover changes with CLI integration tests
  in `crates/cli/tests` using isolated temporary directories.

## Safety and shared interfaces

Follow [SECURITY.md](SECURITY.md). Keep credentials, private fixtures, local
workspaces and build outputs out of commits. Never run imported or generated
programs on the host. Use synthetic data for contract examples.

Label proposed schemas and permissions as drafts until all four maintainers
agree. Document architectural decisions in `docs/adr` and record the source
and usage rights of any added fixture.

## Verification

Run these commands from the repository root for Rust changes.

```powershell
cargo fmt --all --check
cargo build --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

For documentation changes, verify relative links and check the diff for
whitespace errors. Report the checks run, any failures and outstanding reviews.
Mark checklist items complete only when their acceptance criteria are met.
