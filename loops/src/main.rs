fn main() {
    
    println!("Hello, world!");

    loop{
        println!("🦀 RUST is BEAUTIFULL!!!");
    }

    // basic loop:- using loop keyword
    // it will run forever until you explicitly tell it to stop
    // to manually stop it press CTRL-C
    // to stop it on condition use break keyword

    // loop{
    //     println!("Again!!");
    // }

    // let mut x = 0;
    // loop {
    //     println!("Again!!");
    //     if x == 6 {
    //         break;
    //     }
    //     x = x + 1;
    // }

    // while loop:-
    // writing the above code using while loop

    // let mut x = 0;

    // while x != 8 {
    //     println!("{}...", x);
    //     x = x + 1;
    // }

    // looping through collection using while loop

    // let arr = [11, 22, 33, 44, 55];
    // let mut idx = 0;

    // while idx < 5 {
    //     println!("the value is : {}", arr[idx]);
    //     idx = idx + 1;
    // }

    // the above way iterating collection throught while loop is error pron and slow
    // so the better alternative is by using a for loop

    // let arr = [17, 27, 37, 47, 57, 67];

    // for element in arr.iter() {
    //     println!("the value is : {}", element);
    // }

    // using for loop over a RANGE and reversing it

    // for number in (1..7).rev() {
    //     println!("{}!", number);
    // }
    // println!("LIFTOFF!!!");

}
