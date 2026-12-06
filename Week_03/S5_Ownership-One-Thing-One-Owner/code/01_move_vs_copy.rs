// S5 Lab 01 — Move vs. Copy vs. .clone()
// Run in Rust Playground: https://play.rust-lang.org/

fn main() {
    // 1. MOVE (Heap String): ownership transfers from barista_cup to customer_cup
    let barista_cup = String::from("Latte");
    let customer_cup = barista_cup;
    println!("Customer is enjoying: {}", customer_cup);

    // EXPERIMENT: Uncomment the next line to trigger compiler error E0382 (value borrowed after move)!
    // println!("Barista still has: {}", barista_cup);

    // 2. COPY (Stack i32): fixed-size Stack types are copied automatically
    let price: i32 = 65;
    let receipt_price = price;
    println!("Menu: {} EGP | Receipt: {} EGP", price, receipt_price);

    // 3. CLONE (Explicit Heap Deep Copy): brews a second independent String on the Heap
    let kareem_cup = String::from("Latte");
    let mut ahmed_cup = kareem_cup.clone();
    ahmed_cup.push_str(" + Caramel");
    println!("Kareem's cup: {}", kareem_cup);
    println!("Ahmed's cup:  {}", ahmed_cup);
}
