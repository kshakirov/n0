# N0

[Русский](README-RU.md) · [Wiki](context/wiki/Home.md) · [GitHub Wiki](https://github.com/kshakirov/n0/wiki)

An experimental byte-oriented server combining Node.js TCP networking with a Rust HTTP core through N-API. Fixed and chunked bodies are processed incrementally with bulk payload copying. URI routing is an independent prototype, not an integrated feature.

## Computer Science Passport

| Component | Model |
|---|---|
| HTTP request parser | Finite-state control with registers |
| HTTP body parser | Streaming automaton with block data processing |
| URI router | Residual languages, vector rewriting and candidate filtering — experimental |
| Network runtime | Event-driven execution |

## Stack and architecture

Node.js (`node:net`), Rust (edition 2024), napi-rs, Cargo workspace; bounded nuXmv body model.

```text
TCP → Node Buffer/state/arena → N-API → Rust header/body automata
                         ← payload portions and updated state ←
Router prototype → standalone Rust runner (not in HTTP pipeline)
```

## Quick Start

Requires Rust/Cargo, Node.js and make; the current Makefile targets Linux shared libraries. Run from repository root:

```sh
cargo check --workspace
cargo run -p runner
make build
node src/node/main.js
# In another terminal:
node src/node/client.js
```

The demo listens on port 9092 and echoes body portions; it is not a production HTTP response server. Full HTTP compliance and robust malformed-input handling are not claimed.

[Architecture](context/wiki/Architecture.md) · [Memory](context/wiki/Memory-Model.md) · [Decisions](context/decisions/README.md) · [Benchmarks](bench/post-chunked/README.md)
