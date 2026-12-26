fn main() {
    println!("Hello, world!");
    println!("----- Function Called -----");
    // another_function();
    // function with parameters
    // another_function_with_para(67);
    // another_function_with_multi_para(6, 7);

    // ex of block as expresion
    
    // let x = 5;

    // let y = {
    //     let x = 3;
    //     // expresion does not ends with semicolon unlike statements
    //     x + 1
    // };

    // println!("The Value of x is : {}", x);
    // println!("The Value of y is : {}", y);

    // let value = get_six_seven();
    let incremented_value = increment(66);
    println!("The Value of value is : {}", incremented_value);

}

// fn another_function(){
//     println!("Another Function...");
// }

// // the type of each parameter in function signatures MUST be declared!!
// fn another_function_with_para(x : i32){
//     println!("The Value of x is: {}", x);
// }

// fn another_function_with_multi_para(x : i32, y: i32){
//     println!("The Value of x is: {}", x);
//     println!("The Value of y is: {}", y);
// }

// fn get_six_seven() -> i32 {
//     //implicit return => without using return keyword...
//     67
// }

fn increment(value: i32) -> i32 {
    //if we add ; and the end of below line it will generate an error as it will become a statement from an expresion and statements doesn't return any value
    value + 1
    // the error :- mismatched type, expected i32 but found () -- empty tuple...
}


