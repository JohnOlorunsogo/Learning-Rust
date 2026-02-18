use std::io;

fn main() {
    let my_tup: (i32, u32, char) = (11, 43, '🤣');

    let (x, y, z) = my_tup; //destructuring tuples

    println!("x={x}, y={y} and z={z}");

    //Arrays

    let my_array: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];

    println!("Enter an index");

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Enter a valid integer");

    let index: usize = index.trim().parse().expect("Enter a valid integer");

    let element = my_array[index];

    println!("{element}");
}
