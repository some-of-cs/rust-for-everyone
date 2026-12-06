# Practice Case 01 — B2B CRUD SaaS: Stay with Your GC Language

## Scenario
A 6-engineer B2B invoicing SaaS runs on Node.js + PostgreSQL. Average API latency is `45 ms`, while `p99` hits `900 ms` on the monthly reports page. An engineer proposes rewriting the backend in Rust to "eliminate Garbage Collection."

## Apply the 4-Gate Framework
1. **Measure First:** Profiling shows `840 ms` of the `900 ms` `p99` is an unindexed SQL `JOIN` across 2 million invoice rows. V8 GC pauses account for `< 8 ms`. **FAIL.**
2. **Isolate the Hot Path:** The bottleneck is the database query plan, not runtime memory reclamation.
3. **Business Impact:** Adding a composite PostgreSQL index takes 2 hours and cuts `p99` to `35 ms`. A Rust rewrite would take 4–6 months and still hit the same slow SQL query.
4. **Team Readiness:** Zero Rust production experience on a 6-person team with active enterprise feature deadlines.

## Verdict: **DO NOT REWRITE IN RUST**
Fix the SQL index and query caching first. Garbage Collection is **not** your bottleneck.
