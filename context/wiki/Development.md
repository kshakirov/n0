# Development

[Русский](Development-RU.md) · [Home](Home.md)

Requirements: Rust/Cargo supporting edition 2024, Node.js, make and a Linux shared-library build for the current Makefile. From repository root: cargo check --workspace; cargo run -p runner; make build. Start node src/node/main.js, then node src/node/client.js in another terminal. Port: 9092. Client/server are demonstrations, not a complete HTTP application.

The runner contains executable integration checks; cargo test alone does not run those main assertions. The router decoder is WIP, so check its actual outputs rather than treating compilation as correctness.

Documentation ownership: README is a project passport; Wiki is current system knowledge; ADRs justify decisions; issues define tasks; bench owns measurements; Git preserves history. On completion, review architecture, ADR needs, affected Wiki pages, measurements, invariants and duplicate claims. Mirror EN/RU changes together. Source edits require the owner's authorization.

Issue template: Goal, Context, Tasks, Acceptance Criteria, Related ADR, Results. After completion update current knowledge; preserve the issue as a task record.

context/wiki is the local Wiki mirror. Pages use relative Markdown links; source/ADR links are repository-relative here and must be rewritten to repository URLs when publishing into the separate GitHub Wiki repository. This task does not publish automatically.

[Documentation audit](../documentation-audit.md)
