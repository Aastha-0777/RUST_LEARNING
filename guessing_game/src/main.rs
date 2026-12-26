// tells the rust that we are using an external crate...
extern crate rand;

//by using use keyword we bring the libraries to our scope just like #include<> in C.
use rand::Rng;
use std::cmp::Ordering;
use std::io;

//The fn keyword is used to declare a function
//The Main funtion is the staring/entry point of any rust program
fn main() {

    //the println! calls a Rust macro 
    //a function is called without ! 
    // ! in call -> it's a macro 
    println!("Guess the Number!");

    // let keyword is used to declare a variable
    // : u32 says that it is an unsigned Integer of 32-bit
    let secret_number = rand::thread_rng().gen_range(1, 101);

    // loop keyword is used to run a infinite loop
    loop {
        println!("Please input your guess.");

        //by default all the variables and refrences in Rust are immutable
        //the mut keyword is used to make the variable mutable
        let mut guess = String::new();

        //io is std. input/output
        //read_line reads the input
        //expect handeles the error
        //the read_line returns a Result Enum which contains : Ok and Err  
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line.");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num, 
            Err(_) => continue,
        };

        // the {} are used as placeholder to print the value of a variable like accessmodifiers in C.
        println!("You guessed: {}", guess);

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You Win!!");
                break;
            }
        }
    }
}
