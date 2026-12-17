# ADR-002 — Streaming residual-language router

[Русский](ADR-002-residual-language-router.ru.md) · [All decisions](README.md)

Project: N0. Status: **Proposed — selected for experimental implementation**.
Date: 2026-11-23. Component: Rust URI Router. Branch: `dev-optimized`.

## Status

Proposed

The residual-language routing algorithm remains Proposed and experimental. The integration architecture is Accepted by the amendment below.

## Context

I want to select routes while reading the URI sequentially, starting with a single byte. I retain all compatible alternatives, eliminate incompatible routes, support variable-length parameters, and avoid rescanning the URI. I aim to minimize temporary structures and allocations, but their cost still needs measurement.

I considered Radix/Trie, hashing, Brzozowski derivatives, and Boolean matrix algebra. For the first experiment I choose a custom residual-language representation. Neither code nor layout has been validated; this is not a production-readiness decision.

## Mathematical basis

For route language L and consumed prefix p:

```text
D_p(L) = { w | pw ∈ L }
```

This is the set of valid continuations. I represent it through active routes and their working states, without directly computing classical regular-expression derivatives.

## Decision

### Compilation and identity

JS defines routes and retains handler functions. Rust receives a byte representation and returns the original RouteID; JS invokes the corresponding function. Conceptually, parallel arrays associate routes and handlers:

```rust
routes: Vec<Vec<u8>>
handlers: Vec<Handler>
```

`Handler` denotes a JS handler reference here, not an established Rust type. If necessary I sort routes once during compilation, preserving original RouteIDs independently of sorted positions.

### Parameters

I compile a parameter into a dedicated route region, initially 128 bytes, filled with the `{` marker. I retain its name and region boundaries. `/` is the designated segment delimiter. Literal `{`, encoded delimiters, and the precise layout remain unspecified.

### Working set and matching

Each request gets independent mutable candidates; compiled routes remain immutable:

```rust
struct Candidate {
    route_id: usize,
    bytes: Vec<u8>,
}

active.retain_mut(|candidate| step(candidate, byte));
```

This is a sketch, not a complete state layout. For each byte, `step` checks the expected position: a literal match retains a candidate, a mismatch removes it, and a parameter region accepts the byte. A `/` finishes the parameter and switches addressing to the next segment. The prototype will define the required indices and metadata.

### Addressing

The proposed access is `route[base + offset]`: offset tracks input progress, and base switches between compiled regions without moving the suffix. Parameter metadata is expected to occupy a fixed region describing the next route section. Its layout and base-switch mechanism are experimental.

### Completion and result

Prefix compatibility does not establish a full match. At the end of the URI I check whole-path acceptance, then resolve surviving alternatives. Results contain original RouteIDs, working state, and captured parameters. Static-versus-parameter route priorities will be defined separately.

## Rationale

Retain prefix-compatible alternatives without rescanning the URI. Working-copy costs and implementation correctness remain to be verified.

## Invariant

After n bytes, the working set contains all and only routes compatible with the consumed prefix:

```text
Active_(n+1) = Step(Active_n, b_n)
```

I check this invariant in the executable program by comparing candidates against prefix validity, rather than checking only the final answer. Since `retain_mut` cannot restore removed alternatives, premature elimination is invalid.

## Prototype checks

Initial routes:

```text
/users/{id}/name
/update/name
/users/add/
/mail/user/{id}/reset
```

I will check literal matches and eliminations, simultaneous static and parameter alternatives, different parameter lengths and multiple parameters, empty and oversized values, URI termination within a parameter, bytewise input, and arbitrary fragmentation. Checks include array boundaries, the invariant at every prefix, and stable RouteID-to-handler identity.

## Open questions

- Parameter prefix/metadata format and base switching.
- Overflow of the 128-byte region: no policy selected yet.
- Resolution of multiple full matches and separation of static/parameter routes.
- Cost of copying working routes and possibilities for memory reuse.
- URI/query-string boundaries, encoding, and HTTP method matching.

## Alternatives

Radix/Trie is not selected for the first experiment. Hashing alone does not define streaming parameter matching. Brzozowski derivatives provide the mathematical idea, not the literal data representation. Boolean matrix algebra remains a separate research direction for Haskell Proxy.

## Principle

Routing progressively reduces the set of valid URI continuations. The program implements the transformation and checks its invariants. Selecting this experiment does not establish correctness or a performance advantage.

## Verification

Functional tests check data and states; measurements do not prove correctness. Results and methodology live in the [benchmark record](../../bench/post-chunked/README.md). This decision retains its status and number.

## References

[Components](../wiki/Components.md) · [Research](../wiki/Research.md)

## Consequences and implementation clarification

Status remains Proposed. The compiler currently uses a three-byte header and parameter-name suffix. The decoder rewrites copies and drains reservations; retain_mut and base/offset above are experimental options, not descriptions of completed code. Returning alternatives and full acceptance remain unfinished.

## Planned conflict resolution — 2026-12-02

The decoder now returns surviving vectors. Runner checks a middle parameter, trimming spare markers and updating the suffix offset, and retaining both a literal and a parameterized alternative. These are partial checks, not complete acceptance validation.

I plan to store the original RouteID in compiled/working metadata: vector positions change when candidates are removed. The current three-byte header does not preserve RouteID yet.

Encode full-match hits in u128: low 64 bits for routes without parameters, high 64 for parameterized routes. Set bit RouteID or 64 + RouteID respectively. This supports at most 64 original route IDs (0..63), not 128 routes. Set bits only after full-match validation, which still needs implementation.

If the low half is nonzero, discard parameterized hits. Exactly one static bit selects the route; multiple static bits signal an unresolved duplicate/identity conflict, not an arbitrary winner. Method matching remains a separate design question.

Otherwise intersect parameterized hits with precompiled u64 masks grouped by parameter count, testing counts in ascending order. The first nonempty group prefers fewer parameters. Multiple bits within it remain an explicit conflict; tie-breaking is not decided.

All of this is planned, not implemented or benchmarked. A Post tag system was discussed as a research direction; masks and their intersections alone are not a Post tag-system implementation. No tag alphabet, deletion number or production rules have been selected.

## Amendment — PBM integration, 2026-12-10

This amendment replaces the December 2 split-mask and parameter-count priority plan, while retaining it above as decision history. Overall status remains Proposed.

The compiled header is now four bytes: [suffix offset high, suffix offset low, parameter count, original RouteID]. RouteID is assigned in compilation order and survives candidate removal and reservation trimming. It also indexes the fact tape and the intended JS handler table; handler references remain in JS, not in route bytes. JS dispatch is not wired yet.

Compilation returns routes plus a 128-byte fact tape. Each fact has V in bit 7, a positional parameter weight in bits 6–1 and reserved bit 0. Currently all compiled routes are valid. Parameter segment positions counted from the end contribute 2, 4, 8, 16, 32, 64; static segments contribute zero. The initial domain is at most six segments and 128 routes; validation of these limits is not complete.

routes_to_active_word takes surviving route vectors and sets bit RouteID in one u128. PBM accepts that word and a separate immutable fact tape: validation intersects active bits with valid facts, then six descending weight-bit reductions remove active one-bit alternatives only if a nonempty set remains. It returns all minimum-weight survivors, including ties. There is no separate static rule: weight zero wins naturally. This is a Post-inspired bitwise production machine, not a claim to implement a classical tag system.

Runner integration currently checks RouteIDs 3 and 4: active word 24, fact weights 4 and 0, winner word 16 (RouteID 4). This is a working example, not exhaustive verification or a performance result. General full-match validation, final parameters, malformed-input limits, HTTP integration and JS dispatch remain unfinished.

## N-API router holder — 2026-12-15

I am adding a napi-rs `Router` class constructed from the JS route list. The native instance owns the compiled routes and fact tape; `route(uri)` runs candidate decoding and PBM and returns winning RouteIDs. Handler functions stay in Node.js and are selected through `handlers[RouteID]`. The class is not yet wired into the socket request flow; request-target extraction and handler dispatch remain to be connected. This is implementation progress, not a change of ADR status.

## Accepted amendment — Router and JS/Rust request coordination — 2026-12-17

**Status: Accepted.** This amendment records the integration contract and does not replace the residual-language routing algorithm above.

### Context

The socket request flow needs to expose the parsed URI to the router after the HTTP header automaton reaches `HeaderFinished`, then continue streaming body parsing.

### Decision

When the header parser reaches `HeaderFinished`, N-API returns `uriStart`, `uriLength`, and `bodyStart`. JavaScript creates a `Buffer` view of the URI with `subarray` and passes it to `Router.route`; the Router returns winning RouteIDs. JavaScript then calls the request parser again on the same input and arena with `bodyStart`, allowing Rust to initialize the fixed-length or chunked body state once and consume body bytes already present in that network buffer. Later network portions enter the body parser with offset `0`.

The `Router` and its compiled routes are created once before accepting connections. The request algorithm still clones the compiled route vectors into a mutable working set because decoding rewrites candidate vectors. PBM masks are prepared when the Router is constructed. Candidate deletion no longer sorts deletion indices: indices are collected in ascending order and removed in reverse. `remove` and `drain` remain part of the current mutable representation.

### Rationale

This keeps request-specific route mutation isolated from the compiled table and preserves the selected residual-route and PBM algorithms. The reverse deletion pass removes a redundant sort without changing survivor order. We will reconsider copying only if measurements show it materially affects performance.

### Verification

On PMD, one N0 run with Router enabled measured **13,983.75 RPS**, mean latency **0.703 ms**, and p99 **1.64 ms**. One run with the Router call disabled measured **13,830.45 RPS**; p99 was not recorded. Both used a 256 KiB chunked POST with 256 chunks, two `wrk` threads, 10 connections, and a 10-second duration. The observed throughput difference is about 1.1%, which is inconclusive without repeated runs. The enabled run used commit `c84af21`; source revision and raw report for the disabled run were not captured.

These are N0-only measurements. A Node.js comparison must include equivalent application-level routing and request handling; Node.js does not provide an application router in its built-in HTTP server.

### Consequences and limits

- The JS/Rust boundary currently round-trips `bodyStart` through JavaScript for the second call on the same buffer. Later network portions use offset zero.
- `Buffer.subarray` avoids copying the URI in JavaScript; `Router.route` currently copies it into a Rust `Vec` and clones compiled route vectors into its mutable working set.
- Route-ID-to-handler dispatch is the intended JS integration, but this amendment does not claim that handler invocation is complete.
- The benchmark is a single-run observation and does not quantify variance, allocation cost, or Router overhead on short requests.
- No new Router optimization task is opened by this decision.

The residual-language algorithm remains experimental under the original Proposed status; this amendment accepts only the current integration and coordination design.
