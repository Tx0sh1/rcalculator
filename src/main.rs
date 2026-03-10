use std::io;

fn main() {
    
    print!("enter your first number: \n");
    let mut  first_number = String::new();
    io::stdin().read_line(&mut first_number).expect("Error");
    let first_number: u32 = first_number.trim().parse().expect("Please enter a number");

    print!("enter your second number \n");
    let mut second_number = String::new();
    io::stdin().read_line(&mut second_number).expect("Error");
    let second_number: u32 = second_number.trim().parse().expect("Please enter a number");

    print!("enter operator: (add/sub) \n");
    let mut operator = String::new();
    io::stdin().read_line(&mut operator).expect("error");
    let operator: &str = operator.trim();

    match operator {
        "add" => println!("Your answer is {}", first_number + second_number),
        "sub" => println!("Your answer is {}", first_number - second_number),
        _ => println!("wrong operator"),
    }
    
}