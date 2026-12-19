# Contributing

Start with an issue and acceptance criteria. Use a short-lived branch under
feature/core/, feature/ai/, feature/studio/ or feature/verification/.
Include tests, documentation and local check results with each pull request.

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Ownership and capacity

- **Akshay Sharma (`Akshay82480sharma`)** owns core, contracts, storage, Rust
  generation, repair loop, approval/export commands and the hidden acceptance
  tests.
- **Rudrarajsinh Rana (`Rudrarajsinh-Rana`)** owns Python analysis, the AI
  provider interface, CI, fixtures, isolated runner, differential tests,
  benchmarks and security checks.
- Team capacity is 2 people x 3 h x 6 days = 36 team hours/week.
- The Tauri/React studio and the self-improvement layer are deferred until V0.1
  passes.

## Review rules

Each person reviews the other's pull requests. Nobody approves their own.
One approval is required along with passing CI before merge. Contract, schema,
security or architecture changes also need a short ADR in `docs/adr/` and a
24-hour wait before merge. Branch protection and CI configuration are owned by
Rudrarajsinh.
