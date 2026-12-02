# Components

[Русский](Components-RU.md) · [Home](Home.md)

## Node.js Network Layer

Event-driven TCP orchestration; input: socket data; output: payload echo. State: per-socket arrays and pending header. Memory: Node-owned buffers. Algorithm: accumulate headers, call addon, emit written portion. Invariant: body processing state belongs to one connection. Limits: demo closes after one request, unbounded header accumulation, no robust error policy.

[Source](../../src/node/main.js) · [ADR registry](Engineering-Decisions.md)

## N-API Boundary

Typed synchronous bridge; input: two Buffers and three Int32Arrays; output: mutations, or JS error for rejected conversions. State: reconstructed BodyParserState. Memory: borrowed slices per call. Algorithm: decode enum codes, invoke core, encode state. Invariant: numeric state agrees with enum discriminants. Limits: mappings are manual; validation does not cover every parser precondition.

[Source](../../src/rust/addon/src/lib.rs) · [ADR registry](Engineering-Decisions.md)

## Rust Core

Pure library facade; input/output: exported parser functions and state types. Model: composition of byte processors. State and storage are supplied by callers. Algorithm: modules header, body, request, router. Invariant: core does not require Node. Limits: exported functions are experimental, not a stable public ABI.

[Source](../../src/rust/n0-core/src/lib.rs) · [ADR registry](Engineering-Decisions.md)

## HTTP Request Automaton

Finite-state control with registers; input: bytes, header table, phase and body state; output: updated phase, header result and payload. State: Header/Body/Finished plus header-local recognition. Algorithm: parse headers, select body mode, process same-buffer remainder. Invariant: ordinary subsequent header values do not overwrite retained body mode. Limits: incomplete syntax/error handling, case/whitespace restrictions, conflicting framing headers not resolved. Header results are [method, body type, Content-Length].

[Source](../../src/rust/n0-core/src/request.rs) · [ADR registry](Engineering-Decisions.md)

## HTTP Body Automaton

Streaming register automaton; input: bytes, start offset and BodyParserState; output: arena payload, arena_ptr, status and remaining length. State includes delimiter_context. Memory: fresh borrowed arena. Algorithm: bulk-copy known-length data, step through framing. Invariants: framing is excluded; remaining counts data; Success stops consumption. Limits: arena exhaustion, overflow, malformed inputs and terminal-state reuse are not fully handled; no chunk extensions or trailers.

[Source](../../src/rust/n0-core/src/body.rs) · [ADR registry](Engineering-Decisions.md)

## URI Router

Experimental residual-language matcher. Input: route vectors, then an input path; compiler output: byte vectors. Layout: two-byte big-endian suffix offset, one-byte parameter count, literals/128-byte capture regions, then repeated [name length, name]. Decoder mutates owned copies, overwrites markers and drains spare space at '/'; incompatible candidates are removed in descending index order. Target invariant: retain exactly prefix-compatible routes. Limits: decoder returns no alternatives yet; full acceptance, RouteID retention, suffix offsets after draining, final parameters and bounds remain unfinished.

[Source](../../src/rust/n0-core/src/router.rs) · [ADR registry](Engineering-Decisions.md)
