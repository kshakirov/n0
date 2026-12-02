# Glossary

[Русский](Glossary-RU.md) · [Home](Home.md)

- Arena: caller-owned output region for one body-processing call; not a persistent body accumulator.
- HTTP chunk: protocol framing unit; not a TCP data event.
- current_value: remaining payload bytes, or the chunk-size register while reading size.
- arena_ptr / written: useful bytes written in the current call.
- Phase: Header, Body, Finished; distinct from body state.
- delimiter_context: whether pending LF follows size, data, or zero chunk.
- Residual language: continuations compatible with a consumed prefix.
- RouteID: intended original route identity; decoder support is unfinished.
- ABI: binary calling contract; N-API is the native boundary.
- RPS: completed requests per second for a stated workload.
