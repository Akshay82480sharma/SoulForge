# SoulForge foundation checklist

## Day 1 — repository and workspace

- [x] Akshay published the Cargo workspace, core library and CLI on GitHub.
- [x] Akshay verified the Windows build, formatting, Clippy and four CLI tests
  from a clean checkout.
- [ ] Rudrarajsinh Rana (Rudrarajsinh-Rana) independently verifies that repeating `init` preserves project files.

## Next — v0.0.1

Unchecked items await implementation or confirmation in this repository.

- [ ] **Akshay** drafts the [job manifest and permission rules](agent.md)
  and shares a versioned example with Rudrarajsinh for review.
- [ ] **Rudrarajsinh** scaffolds the Python worker, documents the provider interface,
  supplies sample analysis JSON for the shared job, sets up CI and branch checks,
  records fixture licenses, tests valid and invalid manifests and documents the
  isolation design.
- [ ] **Maintainers** agree on a repository license.

> Note: The Tauri/React Studio and the self-improvement layer are deferred until V0.1 passes.

## Before starting v0.1 integration

- [ ] Akshay and Rudrarajsinh validate the same manifest revision and
  record their agreement in the review.
- [ ] A clean checkout of the integrated revision builds on Windows.
- [ ] Required branch checks run on a pull request and block a failing change.

Once these checks pass, the next target is a Python CLI rebuilt in Rust
and compared with the original using independently verified test cases.
