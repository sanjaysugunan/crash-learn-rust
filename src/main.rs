use std::{collections::HashMap, println, vec};

fn main() {
    // unsigned integer
    // u8, u16, u32, u64, u128
    let unsigned: u8 = 10 + 1 * 5;

    // signed integer
    // i8, i16, i32, i64, i128
    let signed: i8 = -10;

    // float is used for decimals
    let float: f32 = 1.2;

    println!("unsign: {} sign: {} float: {}", unsigned, signed, float);

    // char - can only be
    let letter = "c";
    let emoji = "\u{1F600}";

    println!("letter: {}, emoji: {}", letter, emoji);

    let is_true: bool = true && false || true;

    println!("isTrue: {}", is_true);

    // arrays
    let arr: [u8; 3] = [1, 2, 3];
    let other_arr: [u8; 5] = [100; 5];

    println!("index: {}, length: {}", arr[0], other_arr.len());

    // print structure of array and other objects
    println!("{:?}", other_arr);

    // tuples
    let tuple: (u8, bool, f32) = (5, true, 2.1);
    let tuple2 = (3, 5);

    // print structure of tuples
    println!("first {}, second {}, third {}", tuple.0, tuple.1, tuple.2);
    println!("{:?}", tuple2);

    let (a, b, c) = tuple;

    // destructuring
    println!("first {}, second {}, third {}", a, b, c);

    // calling function
    println!("{}", is_even(2));

    // mutability, variables in rust are immutable by default
    let mut numm = 5;
    println!("{}", numm);
    numm = 3;
    println!("{}", numm);

    // arrays and slices
    let arr2 = [0, 1, 2, 3]; // we know the length
    let slice = &arr2[1..3]; // [1,2] don't know the length

    borrowing_slice(arr2, slice);

    // strings
    let str: &str = "hello world";
    println!("{}", str);
    let mut string: String = String::from("Hello World");

    let slice = &string[..6];
    println!("{}", slice.len());

    string.push('1');
    string.push_str("! Bob");
    string = string.replace("Hello", "Bye");
    println!("{}", string);

    // if statements
    let n = 3;
    if n > 0 {
        println!("greater than 0");
    } else if n < 0 {
        println!("less than 0");
    } else {
        println!("is 0");
    }

    // for loop
    for i in 0..6 {
        println!("{}", i);
    }

    // while loop
    let mut i = 0;
    while i < 4 {
        println!("{}", i);
        i += 1;
        if i == 3 {
            println!("exit");
            break; // break or continue
        }
    }

    // match
    let i2 = 5;
    match i2 {
        0 => println!("0"),
        1 | 2 => println!("1,2"),
        3..=4 => println!("3,4"),
        _ => println!("default"),
    }

    // struct
    let name = String::from("Bird");
    let bird = Bird { name, attack: 5 };
    println!("{}", bird.attack);
    bird.print_name();
    println!("{} {}", bird.can_fly(), bird.is_animal());

    // Enums
    let a: MyEnum = MyEnum::A;
    let b: MyEnum = MyEnum::B(5);
    let c: MyEnum = MyEnum::C { x: 10, y: 20 };

    println!("{:?}", a);
    println!("{:?}", b);
    println!("{:?}", c);

    if let MyEnum::B(val) = b {
        println!("{}", val);
    }

    if let MyEnum::C { x, y } = c {
        println!("{} {}", x, y);
    }

    // vector
    let mut vec: Vec<i64> = vec![1, 2, 3, 4, 5];
    vec.len();
    vec[0];
    vec.push(6);
    vec.remove(1);
    println!("{:?}", vec);

    // Hashmap
    let mut map = HashMap::new();
    map.insert(0, "Hi");
    map.insert(1, "Hi2");
    println!("{:?}", map);

    match map.get(&0) {
        Some(str1) => println!("{}", str1),
        None => println!("Doesn't exist in map"),
    }

    match map.get(&2) {
        Some(str) => println!("{}", str),
        _ => println!("Doesn't exist in map"),
    }

    map.remove(&0);
    println!("{:?}", map);

    // Options
    let divide1: Option<i32> = divide(4, 2);
    // let divide2: Option<i32> = divide(2, 3);

    // unwrapping a `Some` variant will extract the value Wrapped.
    println!("{:?} unwraps to {}", divide1, divide1.unwrap());
    // unwrapping a `None` variant will `panic!`

    // Result
    let divide_result = divide_result(1, 2);
    // let res = divide_result.expect("we crashed");

    match divide_result {
        Ok(v) => println!("{}", v),
        Err(v) => println!("{:?}", v),
    }

    // if divide_result.is_ok() {
    //     println!("{}", divide_result.unwrap());
    // }
    // println!("{}", divide_result.unwrap());
    // println!("{}", divide_result.unwrap_or(100));
    // println!("{}", res);
}

// functions
pub fn is_even(num: u8) -> bool {
    let digit: u8 = num % 2;
    digit == 0 // return bool
}

fn borrowing_slice(arr: [u8; 4], slice: &[u8]) {
    println!("{:?}", arr);
    println!("{:?}", slice);
    println!("length: {}", slice.len());
    println!("{} {}", slice[0], slice[1]);
}

// struct
struct Bird {
    name: String,
    attack: u64,
}

impl Bird {
    fn print_name(&self) {
        println!("{}", self.name);
    }
}

// trait
impl Animal for Bird {
    fn can_fly(&self) -> bool {
        true
    }
}

trait Animal {
    fn can_fly(&self) -> bool;
    fn is_animal(&self) -> bool {
        true
    }
}

// Enum
#[derive(Debug)]
enum MyEnum {
    A,
    B(i32),
    C { x: i32, y: i32 },
}

// Options
fn divide(dividend: i32, divisor: i32) -> Option<i32> {
    if dividend % divisor != 0 {
        None
    } else {
        Some(dividend / divisor)
    }
}

// Results
#[derive(Debug)]
enum MyError {
    Error1,
}

fn divide_result(dividend: i32, divisor: i32) -> Result<i32, MyError> {
    if dividend % divisor != 0 {
        Err(MyError::Error1)
    } else {
        Ok(dividend / divisor)
    }
}
