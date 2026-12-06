// S6 Lab 01 — Immutable (&T), Mutable (&mut T) & Flexible &str Borrows
// Run in Rust Playground: https://play.rust-lang.org/

fn print_order(drink: &String) {
    println!("Order name: {}", drink);
} // Borrow ends here — nothing is dropped!

fn count_bytes(drink: &String) -> usize {
    drink.len()
}

fn add_shot(drink: &mut String) {
    drink.push_str(" + Extra Shot");
}

fn add_ice(drink: &mut String) {
    drink.push_str(" + Ice");
}

// Accepting &str works for BOTH &String and string literals!
fn announce_drink(drink: &str) {
    println!("Now preparing: {}", drink);
}

fn main() {
    // 1. Immutable borrows (&String)
    let my_order = String::from("Cappuccino");
    print_order(&my_order);
    let length = count_bytes(&my_order);
    println!("Still mine: {} ({} bytes)", my_order, length);

    // 2. Mutable borrows (&mut String)
    let mut custom_order = String::from("Latte");
    add_shot(&mut custom_order);
    add_ice(&mut custom_order);
    println!("Final custom order: {}", custom_order);

    // 3. Deref coercion with &str
    announce_drink(&custom_order);
    announce_drink("Espresso");
}
