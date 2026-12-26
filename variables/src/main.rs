fn main() {

    //Variables and Mutability :- By default Variables are immutable

    // let x = 67;
    // println!("The Value of x is : {}", x);
    // //give error : cannot assign twice to immutable variable
    // x = 777;
    // println!("The Value of x is : {}", x);

//----------------------------------------------------------------------------------------

    //by putting the mut keyword before the variable name makes the variable mutable
    let mut x = 6;
    println!("The Value of x is : {}", x);
    x = 7;
    println!("The Value of x is : {}", x);

    //OUTPUT OF THE ABOVE CODE :-
    // The Value of x is : 67
    // The Value of x is : 777

    //-----------------------------------------------------

    // DIFFERENCE B/W CONSTANTS AND IMMUTABLE VARIABLES
    // 1. constants are not allowed to use mut keywords.
    // 2. constants are declared using const keyword and not let.
    // 3. the type of constant must be annotated.
    // 4. constants can be declared in any scope.
    
    const MAX_VALUE: u32 = 670000;

    println!("The Vale of MAX_VALUE is : {}", MAX_VALUE);

//--------------------------------------------------------------------------------------------

// SHADOWING :- you can declare the new variable of same name as previous and the new one will shadow the previous one!!

    let x = x + 1;
    let x = x * 2;

    println!("The Value of x is : {}", x);

    //OUTPUT :- The Value of x is : 16

    //DIFFERENCE B/W SHADOWING AND USING MUT KEYWORD
    // 1. by using let we can perform shadowing on a variable even if it is immutable and stays immutable after the trasformations.
    // 2. by using let we are generally creating a new variable, so we can change the type of the variable by reusing the same name.
        // let spaces = "    ";
        // let spaces = spaces.len();

        // this will get a compile-time error :- mismatched type
        // let mut spaces = "    ";
        // spaces = spaces.len();

}
