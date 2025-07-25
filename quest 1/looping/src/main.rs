use std::io;

//I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?


fn main() {

    let ans = "The letter e";
    let mut counter = 0 ;
    loop {
        println!("I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?");
        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);
        counter += 1;
        if input.trim() == ans {
            println!("Number of trials: {}", counter);
            break;
        }
    }



}