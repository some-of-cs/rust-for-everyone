// S5 Lab 03 — Ownership Across Functions & Complete Cafe Lab
// Run in Rust Playground: https://play.rust-lang.org/

fn brew_coffee(drink: &str, size: &str) -> String {
    let mut cup = String::from(size);
    cup.push(' ');
    cup.push_str(drink);
    cup // Ownership moves OUT to the caller
}

fn add_lid_and_return(mut cup: String) -> String {
    cup.push_str(" [With Lid]");
    cup // Ownership moves BACK to the caller
}

fn serve_to_table(cup: String, table: u32) {
    println!("[Table #{}] Served: {}", table, cup);
} // cup is dropped at the end of serve_to_table

fn main() {
    let table_no: u32 = 7;

    // 1. Create -> Modify & Return -> Serve
    let first_cup = brew_coffee("Espresso", "Double");
    let ready_cup = add_lid_and_return(first_cup);
    serve_to_table(ready_cup, table_no);

    // table_no (u32) is Copy, so it is still valid here!
    println!("Table #{} has been served.", table_no);

    // 2. Serving multiple guests from a menu template using .clone()
    let base_order = String::from("Mocha");
    for guest in 1..=3 {
        let guest_cup = base_order.clone();
        serve_to_table(guest_cup, guest);
    }
    println!("Menu template still safe: {}", base_order);
}
