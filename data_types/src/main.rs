fn main() {
//     There are two major subset of data-type in Rust : 

//                                 DATA-TYPE
//                                     |
//              ---------------------------------------------------
//              |                                                 |
//            scalar                                           compound
//              |                                                 |  
//              |                                                 |
// ----------------------------------                 --------------------------
// |            |        |          |                 |                        |
// integers  floating  Booleans characters         tuples                    arrays
//             -point


// Scalar Types:- These Represent a single value.
// ------------------------------------------------
    
//     1. Integers:-
//     -------------
//         - These are the numbers wihout fractional values.
//         - They are of two type Signed(starts with i) and Unsigned(starts with u).

//         Bit | Length | Signed |	Unsigned | Unsigned Range
//         ---------------------------------------------------------------------------------
//         8-bit | i8 | u8 | 0 to 255
//         16-bit | i16 | u16 | 0 to 65,535
//         32-bit | i32 | u32 | 0 to 4,294,967,295
//         64-bit | i64 | u64 | 0 to 18,446,744,073,709,551,615
//         128-bit | i128 | u128 | 0 to 2¹²⁸ - 1
//         Pointer-sized | isize |	usize |	Matches system architecture (32-bit or 64-bit)

//         - You can write integer literals in any of the following format :-

//         Number literals |	Example
//         --------------------------------
//         Decimal     	|   98_222
//         Hex	            |   0xff
//         Octal	        |   0o77
//         Binary	        |   0b1111_0000
//         Byte (u8 only)	|   b'A'

// Basic Mathematical Opreations :- +, -, *, /(division), %(modulo/remainder)

    let sum = 60 + 7;
    let difference = 49.9 - 4.0;
    let product = 5 * 2000;
    let division = 44 / 2;
    let remainder = 45 % 3;

    // boolean type :- true or false

    let isActive: bool = true;

    // character type :-
        // Rust’s char type is 4 bytes in size and represents a Unicode scalar value, which means it can represent a lot more than just ASCII. Accented letters; Chinese, Japanese, and Korean characters; emojis; and zero-width spaces are all valid char values in Rust. Unicode scalar values range from U+0000 to U+D7FF and U+E000 to U+10FFFF inclusive.

    let letter = 'A';
    let rust: char = '🦀';

    // Compound Types:- These Represent a group of multiple value of different data type into one type.
    // --------------------------------------------------------------------------------------------------

    //Tuple:-

    // let tup: (i32, f64, u8) = (500, 6.7, 1);
    let tup = (500, 6.7, 1);
    
    //this is knwon as destructuring, as it breaks the single tuple inot 3 parts
    let (x, y, z) = tup;
     
    println!("The Value of y is : {}", y);

    //index based access :-

    let idx_0 = tup.0;
    let idx_1 = tup.1;

    println!("The value of idx_0 : {} and the value of idx_1 : {}", idx_0, idx_1);

    // Array:- it is also a collection of multiple values of same data type

    let arr = [1, 2, 3, 4, 5];

    //index based access:-

    let arr_idx_0 = arr[0];

    
}
