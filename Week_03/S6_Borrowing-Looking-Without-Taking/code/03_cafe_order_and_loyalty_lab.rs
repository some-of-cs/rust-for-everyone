// S6 Lab 03 — Complete Cafe Order Pipeline, Loyalty Card Loop & Conditional Discount
// Run in Rust Playground: https://play.rust-lang.org/

fn preview_order(order: &String) {
    println!("Preview: {}", order);
}

fn add_addon(order: &mut String, addon: &str) {
    order.push_str(" + ");
    order.push_str(addon);
}

fn check_is_large(order: &String) -> bool {
    order.contains("Large")
}

fn apply_discount(order: &mut String) {
    order.push_str(" [10% OFF]");
}

fn print_final_receipt(order: &String, price: u32) {
    println!("=== RECEIPT ===");
    println!("Item:  {}", order);
    println!("Total: {} EGP", price);
}

fn stamp_loyalty(card: &mut String, visit: u32) {
    card.push_str(" [★]");
    println!("Visit #{} -> {}", visit, card);
}

fn main() {
    // 1. Cafe Order Pipeline (Read -> Mutate -> Conditional Mutate -> Read)
    let mut order = String::from("Large Flat White");
    preview_order(&order);
    add_addon(&mut order, "Oat Milk");
    add_addon(&mut order, "Cinnamon");
    if check_is_large(&order) {
        apply_discount(&mut order);
    }
    print_final_receipt(&order, 95);

    // 2. Mutable Borrow Inside a Loop (borrow starts & ends cleanly each iteration)
    let mut loyalty_card = String::from("Kareem:");
    for visit in 1..=3 {
        stamp_loyalty(&mut loyalty_card, visit);
    }
    println!("Final loyalty card: {}", loyalty_card);
}
