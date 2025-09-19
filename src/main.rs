use std::fs;

pub mod practice;
pub use practice::*;

fn main() {

    // fibbonacci

    println!("The result of fibbonacci is {}", practice::fibbonacci(4));
    // integer type
    let x = 1;
    let mut a = 0;
    
     println!("The value of x is {}", x);

     // for loop
     for i in 0..10 {
        a = a + 10;
        println!("{}", i);
     }
    
    println!("{}", a);
     
     // strings
     let lang: &str = "Rust";
     let c_lang = String::from("Rust in complex variable");
     println!("{}", lang);
     println!("{}", c_lang);

     // char
     let single_char = "R";
     println!("{}", single_char);

     // getting index of a string
     let index_char = lang.chars().nth(7);
    //  println!("{}", index_char.unwrap());
 
     // better way
     match index_char {
        Some(c) => println!("{}", c),
        None => println!("No character at index")
     }

     // conditionals and loops
     let num = 90;
     let result = is_even(num);

     if result {
        println!("{} is even", num);
     }
     else {
        println!("{} is odd", num);
     }

     // loops -> array, map, string

     let sentence = String::from("I am learning Rust langauge");
     let first_word = get_first_word(sentence);

     println!("The first word in the above sentence is {}", first_word);

     let num1 = -9;
     let num2 = 56;
     let sum = add(num1, num2);
     println!("The sum of {} and {} = {}", num1, num2, sum);

     // push more word to a string
     let mut incomplete_sentence = String::from("Rust is ");
     incomplete_sentence.push_str("simple");

     println!("{}", incomplete_sentence);

     // memory management - stack and heap
     // predictable length of data is stored on stack: integer, bool
     // growable or unpredictable length of data is stored on heap for example: string, vector
    // for string, a pointer, len and capacity of the string is stored on the stack but the heap contains the actual value

    stack_fn();
    heap_fn();
    update_string();

    // ownership
    let mut first_str = String::from("Hi there");
    // one way to assign without take ownership
    let second_str = first_str.clone();
    println!("{}", second_str);

    // second way
    first_str = take_ownership(first_str);
    println!("{}", first_str);
    

    // to revoke taking ownership, you can clone (a copy which is very expensive)
    // cloning shld only be done if needed

    // borrowing and references
    // references gives the address or pointer to the string or datatype rather than giving the ownership of the data
    let third_str = &first_str;
     println!("{}", third_str);

     let fourth_str = String::from("Hello there");

     borrow_varaible(&fourth_str);
     println!("{}", fourth_str);

     let mut new_word = String::from("Hi");
     update_word(&mut new_word);

     println!("{}", new_word);

     // SECTION TWO
     // structs - tuple struct and unit struct
     // unit structs are structs that does not have any attributes associated with them
     let user = User {
        active: true,
        username: String::from("Adams Mercy"),
        email: String::from("m.adams1909@gmail.com"),
        sign_in_count: 1
     };

     println!("Username is {}", user.username);

     // implementing structs in rust (meaning you can attach functions to instances of struct)

     struct Rect {
        width: u32,
        height: u32
     }

     impl Rect{
        fn area(&self) -> u32 {
            self.width * self.height // no need forr return here since this is the last line and it should not have semicolon
        }
     }

     let rect = Rect {
        width: 10,
        height: 8
     };

     println!("The area of the rectangle is {}", rect.area());

     let my_direction = Direction::West;
     println!("Current direction is {:?}", my_direction);
     move_around();

     let circle = Shape::Circle(4.0);
     let _square = Shape::Square(5.0);
     let _rectangle = Shape::Rectangle(5.0, 4.0);

     println!("The area of a circle is {}", calculate_area(circle));

     // generic types - can be any letter but "T" is commonly used
     struct Point<T, U> {
        x: T,
        y: U,   
        z: u32
     }

     let angle = Point{x: 2.9, y: -4, z: 8};

     println!("The angles are {}, {}, {}", angle.x, angle.y, angle.z);

    // error handling
    enum Result<T, E> {
        Ok(T),
        Err(E)
    } 
    
    let read_file = fs::read_to_string("example.txt");

    match read_file {
        Ok(content) => {
            println!("File content: {}", content);
        }
        Err(err) => {
            println!("Error: {}", err);
        }
    }
     
    println!("End of error handling");

    let read_file_two = read_from_file("example.txt".to_string());
    
    println!("Second file read: {:?}", read_file_two);

    // Option enum - helps prevent null
    // syntax
    pub enum Option<T> {
        None,
        Some(T)
    }

    let my_string = String::from("rust");
    let find_a = find_first_a(my_string);

    match find_a {
        Some(index) => println!("The letter 'a' is found at index: {}", index),
        None => println!("The letter 'a' is not found in the string")
    }
}

fn find_first_a(s: String) -> Option<i32> {
    for(index, character) in s.chars().enumerate() {
        if character == 'a' {
            return Some(index as i32);
        }
    }

    return None;
}

fn read_from_file(content: String) -> Result<String, String> {
    let result = fs::read_to_string(content);
    match result {
        Ok(content) => Ok(content),
        Err(_) => Err("Error reading file".to_string())
    }
}

// fn for enum example
fn move_around() {
    println!("Changed direction is {:?}", Direction::North);
}

// pattern matching
fn calculate_area(shape: Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Square(side_length) => side_length * side_length,
        Shape::Rectangle(width, height) => width * height,
    }
}

// take ownership without reference

    fn take_ownership(some_string: String) -> String {
        println!("Take ownership: {}", some_string);
        return some_string;
    }
// take ownership with reference

fn borrow_varaible(some_string: &String) {
    println!("Borrowed: {}", some_string);
}

fn update_word(s: &mut String) {
   s.push_str(", beautiful!");
}
// check is even
     fn is_even(n: i32) -> bool {
        if n%2 == 0 {
            return true
        } 
        else {
            return false
        }
     } 

// get first word in a sentence
fn get_first_word(sentence: String) -> String {
    let mut ans = String::from("");

    for char in sentence.chars() {
        ans.push_str(char.to_string().as_str());
        if char == ' ' {
            break;
        }
    }

    return ans;
}

// add two numbers
fn add(y: i8, z: i8) -> i8 {
    return y + z
}

// stack
fn stack_fn() {
    let a = 10;
    let b = 20;
    let c = a + b;

    println!("Stack function: The sum of {} and {} is {}", a, b, c);
}

// heap
fn heap_fn() {
    let s1 = String::from("Hello");
    let s2 = String::from("World!");
    let combined = format!("{} {}", s1, s2);

    println!("Heap function: Combined string is {}", combined);
}

fn update_string() {
    let mut s = String::from("Initial string");
    println!("Before update: {}", s);
    println!("Capacity: {}, length: {}, pointer: {:p}", s.capacity(), s.len(), s.as_ptr());

    s.push_str(" and some additional text");
    println!("After update: {}", s);
    println!("Capacity: {}, length: {}, pointer: {:p}", s.capacity(), s.len(), s.as_ptr());
}

// SECTION TWO
// structs in rust let you structure data together

struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64
}

// enums - helps define various variant ot something

#[derive(Debug)]
enum Direction {
    North,
    East,
    West,
    South
}

// enums with values

enum Shape {
    Circle(f64),
    Square(f64),
    Rectangle(f64, f64)
}

