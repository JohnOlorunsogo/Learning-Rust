fn main() {
    println!("Hello world");

    my_fun(100, 'q', (12, 34, 44));
}

fn my_fun(parm: i32, param_2: char, param_3: (i32, i32, i32)) {
    let (x, y, z) = param_3;
    println!("Hello world from another function. The parameter passed is {parm} and {param_2}");

    println!("Destructured param_3 is {x}, {y} and {z}");
}
