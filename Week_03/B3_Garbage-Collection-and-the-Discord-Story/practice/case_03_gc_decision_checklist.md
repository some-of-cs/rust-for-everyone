# Practice Case 03 — 4-Gate GC vs. Rust Executive Checklist

Use this checklist in architecture reviews before approving any migration from a Garbage-Collected runtime to Rust:

- [ ] **Gate 1 — Proven GC Bottleneck:** Have we captured production `p50` / `p95` / `p99` latency graphs alongside GC pause metrics proving GC (not DB, network, or serialization) drives tail latency?
- [ ] **Gate 2 — Scoped Hot Path:** Is the candidate a single bounded service, worker, or native library (FFI/NIF) rather than a full-company monolith rewrite?
- [ ] **Gate 3 — Measurable ROI:** Have we estimated both **latency/UX impact** (e.g., dropped frames, SLA breaches, reconnect storms) and **infrastructure savings** (RAM/CPU reduction)?
- [ ] **Gate 4 — Rollout & Team Plan:** Do we have a safe shadow-traffic / canary rollout plan and realistic ramp-up time for the owning engineers?

> **Rule of Thumb:** If Gate 1 is unchecked, **profile first** — never rewrite to guess.
