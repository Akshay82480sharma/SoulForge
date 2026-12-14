# Contributing

Start with an issue and acceptance criteria. Use a short-lived branch under
feature/core/, feature/ai/, feature/studio/ or feature/verification/.
Include tests, documentation and local check results with each pull request.

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Alex reviews Akshay's core work. Akshay reviews intelligence, Studio and
verification changes. Request independent validation and passing CI before merge.
Architecture, security and schema changes need two independent reviews.
All four maintainers agree on shared contract changes before integration.
Branch protection and CI still need configuration by Alex.
