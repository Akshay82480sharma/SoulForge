# 0001  Separate the CLI from workspace operations

Proposed by core engineering on 2026-12-14. Pending independent review.

Studio and the CLI will share filesystem behavior. Keep argument parsing and
exit codes in crates/cli and directory creation in crates/core. Use a single
Cargo lockfile so reviewers build the same dependency versions.

A new workspace reserves its root before creating projects and artifacts.
Refusing existing roots avoids adopting unrelated files. If setup fails,
cleanup only attempts to remove empty directories created by this invocation.
A crash may leave a partial root. Inspect it before choosing a fresh path.

## Day 1 handover

Rudrarajsinh Rana (Rudrarajsinh-Rana) can reproduce the README build and contributor checks. Verify that a second
init fails without changing any existing project file. The CLI tests cover
help, the default layout, repeat initialization, custom paths with spaces,
existing files and missing parents. Remote branch checks are pending.

The tests create their own temporary files. No external fixtures are required.

Day 2 begins with draft job contracts and a shared sample for Rudrarajsinh.
No manifest version or permission model has been approved. The foundation gate
requires all four maintainers to validate the same manifest, a clean checkout
build and working branch checks.
