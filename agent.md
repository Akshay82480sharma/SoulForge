# Akshay's Day 2 brief

## Goal

Give the analysis worker, Studio and verification suite one example of a job
they can all read. This is a design task. The manifest format, version and
permission rules are still open for review.

## Proposed deliverables

1. Draft a job schema under `schemas/`. Explain how consumers identify the
   schema version, job, input location, requested operation and output location.
2. Describe what a job may read and write. Propose how to handle missing
   permissions, paths outside the workspace and unsupported versions.
3. Add a synthetic example beside the schema using relative paths. Include
   one invalid example and explain which field should cause rejection.
4. Document how to validate both examples without running the input program.
   Record the expected result for each example.

## Review handoff

| Reviewer | Question to resolve |
| --- | --- |
| Ru | Can the worker locate the input and identify the requested analysis? |
| Viraj | Can Studio display the job and explain validation errors to the user? |
| Alex | Can independent tests reproduce acceptance and rejection and check permissions? |

Akshay records decisions and unresolved questions with the draft. Track
agreement in [TODO.md](TODO.md). All four maintainers must validate the same
revision before integration.
