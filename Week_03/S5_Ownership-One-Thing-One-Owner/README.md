# S5 — Ownership: One Thing, One Owner

> **Outcome:** Understand Rust's **3 Ownership Rules**, distinguish **Move** (Heap types like `String`), **Copy** (fixed-size Stack types like `i32`, `bool`, `(i32, bool)`), and **`.clone()`** (explicit deep copy), trace **Scope & `Drop`** without a Garbage Collector, and pass/return owned values cleanly across functions.

## 🧠 Core Concepts Covered

1. **The 3 Ownership Rules:**
   - Every value in Rust has an **Owner**.
   - There can only be **one owner at a time**.
   - When the owner goes out of **Scope (`}`)**, the value is automatically cleaned up (**`Drop`**).
2. **Move vs. Copy vs. `.clone()`:**
   - **Move (`String`, `Vec<T>`):** Assigning `let b = a;` transfers ownership to `b` and invalidates `a` at compile time (`E0382: borrow of moved value`), preventing **Double Free** bugs.
   - **Copy (`i32`, `f64`, `bool`, `char`, tuples/arrays of Copy types):** Fixed-size Stack values are cheaply copied byte-for-byte, so both variables stay valid.
   - **`.clone()`:** Explicitly allocates a second independent copy on the Heap so both owners can mutate their own data.
3. **Scope, Reassignment & Functions:**
   - Inner `{ ... }` blocks drop local values immediately at `}`.
   - Reassigning a `mut` variable drops the previous Heap value immediately.
   - Passing a `String` into a function moves ownership into the function unless it is returned back (or borrowed — covered in **S6**).

## 💻 Runnable Practice Labs (`code/`)

Open [Rust Playground](https://play.rust-lang.org/) and run each file in order:

| File | Focus |
| :--- | :--- |
| [`code/01_move_vs_copy.rs`](./code/01_move_vs_copy.rs) | Move (`E0382` experiment), Stack `Copy`, and Heap `.clone()` |
| [`code/02_scope_and_drop.rs`](./code/02_scope_and_drop.rs) | Inner scope `Drop`, reassignment `Drop`, and Tuples/Arrays (`Copy` vs. `Move`) |
| [`code/03_functions_and_cafe_lab.rs`](./code/03_functions_and_cafe_lab.rs) | Moving ownership into/out of functions + complete Café Order lab |
