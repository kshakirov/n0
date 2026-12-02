# Research

[Русский](Research-RU.md) · [Home](Home.md)

| Question | Model | Executable evidence / next check |
|---|---|---|
| Can block execution preserve bytewise transitions? | Wirth-style finite-state control with registers | Body model and runner; extend boundary/error checks |
| Can rewriting route vectors preserve every compatible alternative? | Brzozowski residual languages; address rewriting | router compiler/decoder; compare candidate sets after each prefix |
| Can parsing and routing share one URI pass? | Composition of byte transducers | Not integrated; first establish standalone matching |

Parameters currently have a 128-byte reservation. Draining spare markers changes vector addresses and metadata offsets; returning RouteIDs and full matches is still open. This is an interpretation of residual languages, not an implementation of classical regex derivatives. Composition of primitives and mapping models onto physical memory are research themes, not additional implemented subsystems.

[ADR-002](../decisions/ADR-002-residual-language-router.en.md) · [Model](../../nuxmv/body_parse_automaton_ver_5.smv) · [Code](../../src/rust/n0-core/src/router.rs)
