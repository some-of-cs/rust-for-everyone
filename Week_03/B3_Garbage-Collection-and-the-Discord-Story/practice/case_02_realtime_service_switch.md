# Practice Case 02 — Real-Time Stateful Service: Targeted Rust Migration

## Scenario
A real-time chat & presence platform serves **8 million concurrent connections**. One specific microservice — **Presence & Unread Counters** — holds a massive in-memory LRU cache (`12 GB` RAM per node). Every 2 minutes, Garbage Collection scans millions of live heap objects, causing `p99` latency to spike from `12 ms` to `420 ms` and triggering cascading client reconnects.

## Apply the 4-Gate Framework
1. **Measure First:** Flamegraphs and GC logs directly correlate the 2-minute `p99` spikes with full heap mark-and-sweep cycles. **PASS.**
2. **Isolate the Hot Path:** The problem is isolated to **one** small, well-bounded microservice (~3,500 LOC) with a clean gRPC interface. **PASS.**
3. **Business Impact:** Eliminating reconnect storms protects real-time SLA compliance and allows downsizing RAM/CPU fleet capacity by ~40–60%. **PASS.**
4. **Team Readiness:** Two senior engineers can shadow-deploy a Rust replacement alongside the existing service and ramp traffic gradually (`1% → 10% → 100%`). **PASS.**

## Verdict: **TARGETED RUST MIGRATION (Discord Pattern)**
Keep the rest of the platform in its current language; migrate **only** the stateful hot-path service to Rust and verify `p99` flatness under shadow traffic.
