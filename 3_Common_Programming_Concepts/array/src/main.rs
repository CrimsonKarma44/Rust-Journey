use std::{error::Error, io};

fn main() -> Result<(), Box<dyn Error>> {
    let a = [1, 2, 3, 4, 5];
    println!("Please enter an array index.");

    let mut index = String::new();
    // former method
    io::stdin().read_line(&mut index)?;
    // .expect("error reading from standard input")

    // match io::stdin().read_line(&mut index) {
    //     Ok(_) => (),
    //     Err(e) => println!("error: {e}"),
    // }

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let element = a.get(index).ok_or("Index typed out of bounds")?;
    // let element = a[index];

    println!("The value of the element at index {index} is: {element}");

    Ok(())
}
