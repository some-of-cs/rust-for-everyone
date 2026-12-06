// S5 Lab 02 — Scope, Automatic Drop & Compound Types (Tuples / Arrays)
// Run in Rust Playground: https://play.rust-lang.org/

fn main() {
    // 1. Inner Scope & Automatic Drop
    let manager_cup = String::from("Turkish Coffee");
    {
        let guest_cup = String::from("Mint Tea");
        println!("At table: {} & {}", manager_cup, guest_cup);
    } // guest_cup is automatically DROPPED here!

    println!("Manager still has: {}", manager_cup);
    // EXPERIMENT: Uncommenting the next line fails because guest_cup is out of scope.
    // println!("{}", guest_cup);

    // 2. Reassignment Drops the Old Heap Value Immediately
    let mut my_cup = String::from("Latte");
    println!("First drink: {}", my_cup);
    my_cup = String::from("Americano"); // Old "Latte" is dropped right here
    println!("Switched to: {}", my_cup);

    // 3. Tuples & Arrays: Copy if ALL elements are Copy; Move if ANY element is on the Heap
    let simple_bill: (i32, bool) = (65, true);
    let bill_copy = simple_bill;
    let prices: [i32; 3] = [65, 70, 85];
    let prices_copy = prices;
    println!(
        "Bills: {:?} & {:?} | Prices: {:?} & {:?}",
        simple_bill, bill_copy, prices, prices_copy
    );

    let full_order = (65, String::from("Latte"));
    let moved_order = full_order; // Moved because String is not Copy
    println!("Moved order: {:?}", moved_order);
    // EXPERIMENT: Uncommenting the next line triggers E0382!
    // println!("{:?}", full_order);
}
