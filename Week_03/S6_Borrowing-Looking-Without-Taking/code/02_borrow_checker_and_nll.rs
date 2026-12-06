// S6 Lab 02 — Borrow Checker Rules, Non-Lexical Lifetimes (NLL) & Dangling Prevention
// Run in Rust Playground: https://play.rust-lang.org/

// Safe alternative to returning a dangling reference: return the owned String!
fn make_real_note() -> String {
    let note = String::from("Real Note");
    note
}

// EXPERIMENT (E0106 — Dangling Reference):
// Uncommenting this function will fail to compile because temp_note dies at '}'!
// fn make_ghost_note() -> &String {
//     let temp_note = String::from("Ghost");
//     &temp_note
// }

fn main() {
    let mut notes = String::from("Rust Week 3");

    // Multiple immutable readers at the same time: ALLOWED
    let reader_one = &notes;
    let reader_two = &notes;
    println!("Readers saw: {} | {}", reader_one, reader_two);
    // Thanks to Non-Lexical Lifetimes (NLL), both readers end right here!

    // Now a mutable writer is ALLOWED because no readers are used below
    let writer = &mut notes;
    writer.push_str(" — Approved!");
    println!("Writer updated: {}", writer);

    // EXPERIMENT (E0499 — two &mut at once):
    // let w1 = &mut notes;
    // let w2 = &mut notes;
    // println!("{} | {}", w1, w2);

    // EXPERIMENT (E0502 — & and &mut overlapping):
    // let r = &notes;
    // let w = &mut notes;
    // println!("{} | {}", r, w);

    let safe = make_real_note();
    println!("Returned safely: {}", safe);
}
