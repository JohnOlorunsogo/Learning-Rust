fn main() {
    let y: i32 = {
        println!("God is good");
        45
    };

    println!("y is {y}");

    return_five();
}

fn return_five() -> i32 {
    println!("This function returns 5");

    5
}
