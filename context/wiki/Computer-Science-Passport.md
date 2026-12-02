# Computer Science Passport

[Русский](Computer-Science-Passport-RU.md) · [Home](Home.md)

| Component | Computational model | Implementation |
|---|---|---|
| Request/header parser | Finite-state control with registers | Implemented subset; headers are reparsed from accumulated input |
| Body parser | Streaming state machine with block data transitions | Fixed and chunked |
| URI Router | Residual-language interpretation, address rewriting, alternative filtering | Experimental compiler and incomplete decoder |
| Network runtime | Event-driven execution | Node.js event loop, synchronous N-API calls |

The body [nuXmv model](../../nuxmv/body_parse_automaton_ver_5.smv) is bounded and assumes limits on counters and arena space. It does not prove the entire Rust implementation correct. The router's residual-language invariant remains a research target.
