fn main() {
    println!("Hello, world!");

    //basic if statement
    // if we put condition inside parenthisis then it will generate a warnning that it is not neccessory
    if 5 < 7 {
        println!("The Condition was TRUE...");
    }

    //if - else statemets

    let num = 67;

    // the blocks of code associated wiht the condition in if expessions are called arms.
    // here condition MUST must return bool any thing else will generate an error like :- if 1 {...} 
    if num / 2 == 0 {
        println!("The Condition was TRUE...");
    }else{
        println!("The Condition was FALSE...");
    }

    // if...else if...else... statements

    if num > 0 {
        println!("The Number is Positive...");
    }else if num < 0 {
        println!("The Number is Negative...");
    }else{
        println!("The Number is ZERO...");
    }

    // using if in a let statement
    // as if is an expression we can use it on the left side of the let statement to assign a value
    // for example :-
    let condition = true;

    // in this type of structure the data type of both if and else statement expression must be same else it will generate an error 
    let value = if condition {
        67
    }else{
        13
    };

    println!("The Value of value is : {}", value);

    

}
