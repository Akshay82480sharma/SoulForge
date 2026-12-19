# 0002  Transition to a two-person maintainer team

- Status: Proposed
- Date: 2026-12-19

## Context

SoulForge previously operated with four maintainers (`Akshay82480sharma`,
`Ru-2008`, `Viraj14-tech`, and `Million-Alex-Swain`). `Viraj14-tech` (Viraj) and
`Million-Alex-Swain` (Alex) have stepped away from the team, and Rudrarajsinh Rana
now uses the GitHub handle `Rudrarajsinh-Rana` (replacing `Ru-2008`).

Team capacity is now 2 people x 3 h x 6 days = 36 team hours/week.

## Decision

1. **Maintainers and ownership**
   - `Akshay82480sharma` (Akshay Sharma) owns core, contracts, storage, Rust
     generation, repair loop, approval/export commands, and the hidden
     acceptance tests.
   - `Rudrarajsinh Rana (Rudrarajsinh-Rana)` owns Python analysis, the AI
     provider interface, CI, fixtures, isolated runner, differential tests,
     benchmarks, and security checks.
   - `.github/CODEOWNERS` assigns each path exclusively to `@Akshay82480sharma`
     or `@Rudrarajsinh-Rana`.

2. **Review and merge rules**
   - Each person reviews the other's pull requests. Nobody approves their own.
   - One approval is required before merge, along with passing CI.
   - Contract, schema, security, or architecture changes also require a short ADR
     in `docs/adr/` and a 24-hour wait before merge.

3. **Scope deferral**
   - The Tauri/React studio and the self-improvement layer are deferred until
     V0.1 passes.

## Consequences

- `CONTRIBUTING.md`, `AGENTS.md`, `agent.md`, `TODO.md`, `.github/CODEOWNERS`,
  and `docs/adr/0001-workspace.md` are updated to reflect the two-person model
  and remove references to former maintainers.
- Review throughput is bounded by 36 team hours/week, so V0.1 focuses on core
  CLI, analysis, generation, and verification before UI or self-improvement
  work begins.
