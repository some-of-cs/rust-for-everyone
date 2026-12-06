# S6 — Borrowing: Looking Without Taking

> **Outcome:** Pass values to functions via **Immutable References (`&T`)** and **Mutable References (`&mut T`)** without transferring ownership, master the **Borrow Checker's 2 Rules** (`E0499`, `E0502`), understand **Non-Lexical Lifetimes (NLL)**, avoid **Dangling References (`E0106`)**, and prefer `&str` in function signatures.

## 🧠 Core Concepts Covered

1. **Immutable (`&T`) vs. Mutable (`&mut T`) References:**
   - `&T` lets a function **read** a value without taking ownership (unlimited readers allowed simultaneously).
   - `&mut T` lets a function **modify** a value in place (requires `let mut` on the owner and `&mut` at the call site).
2. **The Borrow Checker's 2 Golden Rules:**
   - At any given time, you may have **either** any number of immutable references (`&T`) **or** **one** mutable reference (`&mut T`) — never two `&mut` at once (**`E0499`**) and never `&` + `&mut` overlapping (**`E0502`**).
   - **References must always be valid:** a reference can never outlive the owner it points to (prevents **Dangling References / `E0106`**).
3. **Non-Lexical Lifetimes (NLL) & `&str`:**
   - A borrow ends at its **last point of use**, not necessarily at the closing brace `}`.
   - Writing `fn announce(drink: &str)` accepts **both** `&String` (via Deref Coercion) and string literals (`&str`).

## 💻 Runnable Practice Labs (`code/`)

Open [Rust Playground](https://play.rust-lang.org/) and run each file in order:

| File | Focus |
| :--- | :--- |
| [`code/01_immutable_and_mutable_borrows.rs`](./code/01_immutable_and_mutable_borrows.rs) | `&String` read borrows, `&mut String` edits, and `&str` flexibility |
| [`code/02_borrow_checker_and_nll.rs`](./code/02_borrow_checker_and_nll.rs) | Non-Lexical Lifetimes (NLL), commented `E0499`/`E0502`/`E0106` experiments, and safe owned return |
| [`code/03_cafe_order_and_loyalty_lab.rs`](./code/03_cafe_order_and_loyalty_lab.rs) | Full Café Order pipeline, loop `&mut` loyalty stamps, and conditional discount lab |
