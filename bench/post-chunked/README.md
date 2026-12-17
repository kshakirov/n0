# POST benchmark methodology and results

[Русский](README-RU.md) · [Wiki](../../context/wiki/Performance.md)

## Reproduce

Requirements: Linux, Node.js, Rust/Cargo, wrk and ss; nm and pidstat for profiling. Use the isolated test checkout, never a production listener. Scripts bind localhost:18083 and refuse an occupied port.

```sh
bash bench/post-chunked/run-all.sh
# Fixed body, one N0 run after building:
REQUEST_SCRIPT=bench/post-chunked/request-fixed.lua bash bench/post-chunked/run.sh n0
# Profiling, separately:
bash bench/post-chunked/profile.sh n0
```

run-all builds release, tests N0, waits 65 seconds, then tests node:http. run.sh alone requires cargo build --release -p addon followed by copying target/release/libn0.so to target/release/n0.node. Ctrl-C cleans up the test server.

Each run uses two wrk threads, 10 connections and 10 seconds, Connection: close. The raw chunked request uploads 256 KiB in 256 HTTP chunks of 1024 bytes. TCP portions can split or combine those chunks. Fixed uploads the same size with Content-Length. Both servers count useful bytes without accumulating the body, responding after completion. The check verifies length, not a checksum. N0 arena allocations and copies are included. No automatic warm-up/repeated series is implemented.

The simple chunked value is supported; complete Transfer-Encoding grammar is not.

## Results / Результаты

| Date | Source evidence | Workload | RPS | Mean / p99 ms |
|---|---|---|---:|---|
| 2026-11-10 | 69506bf + dirty request reorder | N0 chunked loop | 4211.62 | 2.35 / 3.35 |
| 2026-11-10 | same setup | node:http chunked | 4162.01 | 2.38 / 3.28 |
| 2026-11-12 | dirty body.rs later committed as 828b545 | N0 chunked bulk copy | 14377.20 | 0.670 / 1.64 |
| 2026-11-17 | dirty fixed implementation present by 5a164b7 | N0 fixed bulk copy | 14592.81 | 0.655 / 1.67 |
| 2026-12-17 | c84af21; Router enabled, PMD | N0 chunked POST + `/upload` routing | 13983.75 | 0.703 / 1.64 |
| 2026-12-17 | c84af21 + local Router call disabled; PMD | Same workload, Router disabled | 13830.45 | — / not recorded |

The four historical runs above had zero unsuccessful HTTP status codes. The December 17 Router-enabled run also reported zero non-2xx/3xx responses; status errors for the Router-disabled run were not recorded. Different-day single runs are not controlled A/B tests: the observed chunked ratio of 3.41 is not a guaranteed speedup. No older fixed baseline or allocation measurements exist for these runs.

Environment: pmd, Linux x86-64, isolated ~/repos/n0-post-optimized worktree, release addon, originally Node v24.14.1. Exact CPU configuration, every tool version and dirty-source checksums are not fully captured in this repository. Sources were copied into an older checkout; its metadata commit alone cannot identify the tested sources. Raw reports remain on pmd under bench/var/post-chunked; the November 10 comparison is 20261110T122016Z-comparison. The all-400 run is excluded.

The December 17 Router comparison is a single run per configuration on PMD using `wrk -t2 -c10 -d10s`, 256 KiB chunked POSTs with 256 chunks. Throughput differed by about 1.1% in favor of the Router-enabled run. Treat this as inconclusive: the disabled run's p99 and raw report were not retained, and there were no repeats. The enabled run's raw report is in `~/repos/n0-post-router/bench/var/post-chunked/20261217T153331Z-n0`. These N0-only measurements do not establish a performance comparison against Node.js without equivalent application-level routing.

For future runs retain commit, dirty diff/checksum, CPU/OS/affinity/background load, Node/Rust/wrk versions, workload/framing/sizes, concurrency, keep-alive, duration, warm-up, HTTP/socket errors, latency and raw files. Report CPU/allocations only when measured. Alternate baseline/candidate with equal warm-up and cooldown. wrk Transfer/sec describes response bytes, not uploaded body bandwidth. RSS is not allocation volume.
