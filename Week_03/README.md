# Week 03 — Block 3: The Big Idea: Ownership

Welcome to **Block 3** of **Rust for Everyone**! In this block, you will master Rust's signature superpower — **Ownership** and **Borrowing** — and then step back to see why eliminating **Garbage Collection (GC)** pause spikes mattered at massive scale in the real-world **Discord** engineering story.

## 📦 Episodes in This Block

| Episode | Track | Topic | Folder & Resources |
| :--- | :--- | :--- | :--- |
| **S5** | 🛠️ Build with Rust | **Ownership — One Thing, One Owner** | [`S5_Ownership-One-Thing-One-Owner/`](./S5_Ownership-One-Thing-One-Owner) *(Move vs. Copy vs. `.clone()`, Scope & `Drop`, Ownership with Functions, `E0382`, and 3 runnable Rust Playground labs)* |
| **S6** | 🛠️ Build with Rust | **Borrowing — Looking Without Taking** | [`S6_Borrowing-Looking-Without-Taking/`](./S6_Borrowing-Looking-Without-Taking) *(`&T` vs. `&mut T`, Borrow Checker rules `E0499`/`E0502`, Non-Lexical Lifetimes, Dangling References `E0106`, `&str` vs. `&String`, and 3 runnable labs)* |
| **B3** | 📊 Business & Engineering | **Garbage Collection & the Discord Story** | [`B3_Garbage-Collection-and-the-Discord-Story/`](./B3_Garbage-Collection-and-the-Discord-Story) *(GC pause spikes & `p99` tail latency, Discord's 2019–2026 Rust journey, and 3 executive decision practice cases)* |

## 🚀 How to Use This Folder
1. **Learners (`S5` → `S6`):** Open [`S5_Ownership-One-Thing-One-Owner`](./S5_Ownership-One-Thing-One-Owner) and [`S6_Borrowing-Looking-Without-Taking`](./S6_Borrowing-Looking-Without-Taking), paste each `.rs` file from `code/` into [Rust Playground](https://play.rust-lang.org/), and predict the output (or compiler error) before pressing **Run**.
2. **Decision-Makers (`B3`):** Open [`B3_Garbage-Collection-and-the-Discord-Story`](./B3_Garbage-Collection-and-the-Discord-Story) and work through the 3 scenarios in `practice/` using the 4-gate GC vs. Rust decision framework.
