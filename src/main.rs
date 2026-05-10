use std::io;

struct Bill {
    name: String,
    amount: f64,
}

fn get_input() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");
    input.trim().to_string()
}

fn parse_amount(input: &str) -> Option<f64> {
    match input.parse::<f64>() {
        Ok(num) => Some(num),
        Err(_) => None,
    }
}

fn add_bill(bills: &mut Vec<Bill>) {
    println!("Enter bill name:");
    let name = get_input();

    println!("Enter amount:");
    let amount_str = get_input();

    let amount = match parse_amount(&amount_str) {
        Some(num) => num,
        None => {
            println!("Invalid amount. Please enter a number.\n");
            return;
        }
    };

    bills.push(Bill { name, amount });
    println!("Bill added!\n");
}

fn view_bills(bills: &Vec<Bill>) {
    if bills.is_empty() {
        println!("No bills yet.\n");
        return;
    }

    println!("Your Bills");
    for bill in bills {
        println!("{}: KES {:.2}", bill.name, bill.amount);
    }
    println!();
}

fn remove_bill(bills: &mut Vec<Bill>) {
    if bills.is_empty() {
        println!("No bills to remove.\n");
        return;
    }

    view_bills(bills);

    println!("Enter the name of the bill to remove:");
    let name = get_input();

    let index = bills.iter().position(|bill| bill.name == name);

    match index {
        Some(i) => {
            bills.remove(i);
            println!("Bill removed!\n");
        }
        None => println!("Bill '{}' not found.\n", name),
    }
}

fn edit_bill(bills: &mut Vec<Bill>) {
    if bills.is_empty() {
        println!("No bills to edit.\n");
        return;
    }

    view_bills(bills);

    println!("Enter the name of the bill to edit:");
    let name = get_input();

    let index = bills.iter().position(|bill| bill.name == name);

    match index {
        None => {
            println!("Bill '{}' not found.\n", name);
        }
        Some(i) => {
            println!("Enter new name (current: {}):", bills[i].name);
            let new_name = get_input();

            println!("Enter new amount (current: KES {:.2}):", bills[i].amount);
            let amount_str = get_input();

            let new_amount = match parse_amount(&amount_str) {
                Some(num) => num,
                None => {
                    println!("Invalid amount. Edit cancelled.\n");
                    return;
                }
            };

            println!("Save changes? (y to confirm, anything else to cancel):");
            let confirm = get_input();

            if confirm == "y" {
                bills[i].name = new_name;
                bills[i].amount = new_amount;
                println!("Bill updated!\n");
            } else {
                println!("Edit cancelled. No changes made.\n");
            }
        }
    }
}

fn main() {
    let mut bills: Vec<Bill> = Vec::new();

    loop {
        println!("Bill Manager");
        println!("1. Add Bill");
        println!("2. View Bills");
        println!("3. Remove Bill");
        println!("4. Edit Bill");
        println!("0. Quit");
        println!("Enter choice:");

        let choice = get_input();

        match choice.as_str() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "0" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice, try again.\n"),
        }
    }
}