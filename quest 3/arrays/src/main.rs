use arrays::*;

fn main() {
    let _a = (1..=10);
    // let b = [_];

    // println!("The sum of the elements in {:?} is {}", a, sum(&a));
    // println!("The sum of the elements in {:?} is {}", b, sum(&b));
    println!(
        "Array of {} elements filled with 10 = {:?} , len = {}",
        thirtytwo_tens().len(),
        thirtytwo_tens(),
        thirtytwo_tens().len()
    );
}
