# B3 — Garbage Collection & the Discord Story

> **Outcome:** Understand how **Garbage Collection (GC)** pause spikes impact **tail latency (`p99`)**, analyze **Discord's real-world Rust journey (2019–2026)** from official engineering posts, and apply a **4-Gate Decision Framework** to decide when a team should stay with a GC language versus migrate a hot service to Rust — with **zero coding required**.

## 📊 Evidence & Official Sources

1. **May 2019 — Scaling Elixir with Rustler NIFs ([Discord Engineering Blog](https://discord.com/blog/using-rust-to-scale-elixir-for-11-million-concurrent-users)):** Discord kept Elixir for high-level orchestration and dropped in a Rust **SortedSet** NIF to scale past **11 million concurrent users** without rewriting their entire stack.
2. **February 2020 — Read States Service: Go → Rust ([Discord Engineering Blog](https://discord.com/blog/why-discord-is-switching-from-go-to-rust)):** Discord's **Read States** service suffered **every-2-minute latency & CPU spikes** caused by Go's forced periodic Garbage Collector scanning an enormous in-memory LRU cache. Rewriting that single service in Rust eliminated the GC spikes, cut tail latency, and lowered CPU/memory overhead.
3. **November 2026 — Desktop Client Evaluation ([InfoQ](https://www.infoq.com/news/2026/11/discord-rust-rewrite-gpui-zed/)):** Discord's ongoing exploration of Rust + GPU-accelerated UI (**GPUI**) shows that memory predictability and frame-time consistency matter on the client just as much as on backend servers.

## 🧭 The 4-Gate GC vs. Rust Decision Framework

Before rewriting any production service from a GC language (Go, Java, C#, Node.js, Python) into Rust, verify all four gates:

1. **Measure First:** Do real production graphs prove that **GC pauses** (not database queries, network I/O, or N+1 loops) are causing your `p99` latency spikes?
2. **Isolate the Hot Path:** Can you rewrite **one critical service or library** (like Discord's Read States or SortedSet NIF) instead of a risky full-system rewrite?
3. **Quantify Business Impact:** Do those `p99` spikes measurably hurt SLA contracts, real-time UX, or cloud infrastructure spend?
4. **Assess Team Readiness:** Does your team have bandwidth for the Rust onboarding curve without stalling core product delivery?

## 📝 Executive Practice Cases (`practice/`)

| File | Scenario |
| :--- | :--- |
| [`practice/case_01_crud_saas_stay.md`](./practice/case_01_crud_saas_stay.md) | B2B SaaS CRUD API with slow dashboards — why rewriting in Rust is the **wrong** move |
| [`practice/case_02_realtime_service_switch.md`](./practice/case_02_realtime_service_switch.md) | High-concurrency stateful notification router with periodic `p99` GC spikes — when a targeted Rust rewrite **wins** |
| [`practice/case_03_gc_decision_checklist.md`](./practice/case_03_gc_decision_checklist.md) | Reusable 4-Gate GC vs. Rust Architecture Review Checklist |
