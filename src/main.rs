use std::cell::RefCell;
use std::cmp::Ordering;
use std::error::Error;
use std::io::{self, stdin, ErrorKind, Read};
use std::collections::*;
use std::env;
use std::fmt::{Debug, Display};
use std::fs::File;
use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

use rand::Rng;

pub mod garden;
pub use crate::garden::Garden;
use crate::garden::vegetables::asparagus as asparagus;


// Declaring Constants
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() -> Result<(), Box<dyn Error>> {   // `main` can also return `()`
    // `Box` is a smart pointer that allocates data on the heap rather than the stack.
    // What remains on the stack is the pointer to the heap data.
    // You’ll use them most often in these situations:
    // - When you have a type whose size can’t be known at compile time, and you want to use a value of that type in a
    //   context that requires an exact size
    // - When you have a large amount of data, and you want to transfer ownership but ensure that the data won’t be copied
    //   when you do so
    // - When you want to own a value, and you care only that it’s a type that implements a particular trait rather than
    //   being of a specific type
    // The `dyn` keyword indicates that the type inside the box is a trait object, which means that we don’t know the exact
    // type of the value at compile time. Instead, we only know that the value will implement the `Error` trait.

    let args: Vec<String> = env::args().collect();
    dbg!(args);

    // This is a statement. Statements are instructions that perform some action and do not return a value.
    let mut t = true;
    if t {  // Rust will not automatically try to convert non-Boolean types to a Boolean
        println!("t is true");
    } else {    // `else if` is also available
        println!("t is false");
    }
    let z: char = 'ℤ'; // with explicit type annotation
    let heart_eyed_cat = '😻';
    let number = if t { 5 } else { 6 }; // If the types are mismatched, we’ll get an error.
    let mut s1 = String::from("Hello, world!");
    s1.push_str(" This is a string.");
    let s2 = s1;    // `s1` is no longer valid because its ownership has been moved to `s2`
                            // Consider cloning the value if the performance cost is acceptable if you need to use s1 after
                            // this point: `let s2 = s1.clone();`
                            //
                            // Rust has a special annotation called the Copy trait that we can place on types that are stored
                            // on the stack, as integers are. If a type implements the Copy trait, variables that use it do
                            // not move, but rather are trivially copied, making them still valid after assignment to another
                            // variable.
                            // Rust won’t let us annotate a type with Copy if the type, or any of its parts, has implemented
                            // the Drop trait. If the type needs something special to happen when the value goes out of scope
                            // and we add the Copy annotation to that type, we’ll get a compile-time error.
                            // As a general rule, any group of simple scalar values can implement Copy, and nothing that
                            // requires allocation or is some form of resource can implement Copy. Here are some of the types
                            // that implement Copy:
                            // + All the integer types, such as u32.
                            // + The Boolean type, bool, with values true and false.
                            // + All the floating-point types, such as f64.
                            // + The character type, char.
                            // + Tuples, if they only contain types that also implement Copy. For example, (i32, i32)
                            //   implements Copy, but (i32, String) does not.
    print!("{s2} The constant THREE_HOURS_IN_SECONDS is: {THREE_HOURS_IN_SECONDS}\n");
    print!("The character z is: {z}\n");
    print!("The character heart_eyed_cat is: {heart_eyed_cat}\n");
    print!("The number is: {number}\n");
    let s1 = String::from("Hello, ");   // `s1` is valid again because we created a new String
    let s2 = String::from("world!");
    let s3 = s1 + &s2;   // `s1` is no longer valid because its ownership has been moved to `s3`
    let _first_letter = &s3[0..1];   // String slices are references to a portion of a String
    for c in s3.chars() {   // The `chars` method returns an iterator over the `char`s of a string slice.
        print!("{c} ");
    }
    print!("\n");
    for b in s3.bytes() {   // The `bytes` method returns an iterator over the bytes of a string slice.
        print!("{b} ");
    }
    print!("\n");

    // variables and mutability
    let x = rand::thread_rng().gen_range(0..9);    // immutable
                                                        // The kind of range expression we’re using here takes the form
                                                        // `start..=end` and is **inclusive** on the lower and upper bounds
    let mut y = 5; // mutable
    println!("x = {x} and y = {y}");
    y = {
        let x = 3;
        x + 1_000   // Number literals can also use _ as a visual separator to make the number easier to read
        // Expressions do not include ending semicolons
    };
    println!("x = {x} and y + 2 = {}", y + 2);

    let spaces = "   "; // This variable is immutable, and its type is `&str`, which is a string slice.
    let spaces = spaces.len();   // We’re not allowed to mutate a variable’s type even if we use the `mut` keyword.
                                        // However, we can *shadow* the previous variable by declaring a new variable with
                                        // the same name.
    println!("The length of spaces is: {spaces}");

    // Integer Types in Rust
    // 8-bit                    i8	    u8
    // 16-bit                   i16	    u16
    // 32-bit                   i32	    u32
    // 64-bit                   i64	    u64
    // 128-bit                  i128	u128
    // Architecture-dependent	isize	usize

    let mut counter = 0;
    let _result = loop {
        counter += 1;

        println!("Please input a number.");
    
        let mut z = String::new();
    
        // receive user input
        let input_handle = stdin();
        input_handle
            .read_line(&mut z) // references are immutable by default
            .expect("Failed to read line"); // `read_line` puts whatever the user enters into the string we pass to it,
                                            // but it also returns a `Result`` value. `Result` is an enumeration, often called
                                            // an enum, which is a type that can be in one of multiple possible states.
                                            // We call each possible state a variant.
                                            //
                                            // The purpose of these Result types is to encode error-handling information.
                                            // `Result`’s variants are `Ok` and `Err`. The `Ok` variant indicates the operation
                                            // was successful, and it contains the successfully generated value.
                                            // The `Err` variant means the operation failed, and it contains information about
                                            // how or why the operation failed.
    
        // Shadowing lets us reuse the guess variable name rather than forcing us to create two unique variables
        let z = match z.trim().parse::<u32>() {
            Ok(num) => num,
            Err(_) => continue,
        };
    
        println!("Your input: {z}");
    
        // A `match` expression is made up of arms. An arm consists of a pattern to match against, and the code that should be
        // run if the value given to `match` fits that arm’s pattern. Rust takes the value given to `match` and looks through
        // each arm’s pattern in turn. Patterns and the `match` construct are powerful Rust features: They let you express a
        // variety of situations your code might encounter, and they make sure you handle them all.
        match z.cmp(&x) {
            Ordering::Less => println!("Your input is less than x"),
            Ordering::Greater => println!("Your input is greater than x"),
            Ordering::Equal => {
                println!("Your input is equal to x");
                break counter;  // This value will be returned out of the loop so that you can use it
            },
            // You have to cover all possible cases when using `match`, or the code will not compile.
            // If you want to ignore a value, you can use `_` as a catchall pattern.
            // You can also use `other => { /* code */ }` to catch all other cases, and the value will be bound to the
            // variable `other`.
        }
    };
    'outer: loop {
        while t {
            println!("This is the while loop");
            t = false;
        }
        for number in (1..4).rev() {
            println!("{number}!");
        }
        loop {
            println!("This is the inner loop");
            break 'outer;    // You can use a label to break out of an outer loop from within an inner loop
        }
    }

    // tuple
    let tup: (i32, f64, u8) = (500, 6.4, 1);
    let (_x, y, _z) = tup;
    let z = tup.2;
    println!("The value of y is: {y}, and the value of z is: {z}");

    // array
    let a = [3; 5];
    print!("The value of the array a is: {a:?}\n");
    let mut a: [i32; 5] = [1, 2, 3, 4, 5];
    println!("The value of the first element is: {}", a[0]);    // If the index is greater than or equal to the length,
                                                                // Rust will panic. This check has to happen at runtime.
    for element in a {
        println!("The value of the element is: {element}");
    }

    // function
    a[1] = five();
    another_function(a[1], 'h');
    takes_ownership(String::from("Hello, world!"));
    takes_and_gives_back(String::from("Hello, world!"));
    calculate_length(&String::from("Hello, world!"));   // Mutable references have one big restriction: If you have a
                                                        // mutable reference to a value, you can have no other references
                                                        // to that value. This code that attempts to create two mutable
                                                        // references to s will fail.
                                                        // Furthermore, Rust enforces a similar rule for combining mutable
                                                        // and immutable references.
    let mut s = String::from("hello world");
    let _hello = &s[..5];
    let _world = &s[6..];
    let _word = first_word(&s);
    s.clear();  // Notice that `_word` is no longer valid here, because we have a mutable reference to `s` and we are trying
                // to modify it. Rust disallows the mutable reference in `clear` and the immutable reference in `_word` from
                // existing at the same time.
    // closures
    let hello = || println!("Hello");
    hello();
    let add = |a, b| a + b;
    println!("The value of add is: {}", add(5, 6));

    // struct
    let mut user1 = build_user(String::from("someusername123"), String::from("someone@example.com"));
    user1.email = String::from("anotheremail@example.com");
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1 // The syntax `..` specifies that the remaining fields not explicitly set should have the same value as the
                // fields in the given instance.
    };
    let black = Color(0, 0, 0);
    let _red = black.0;
    let _green = black.1;
    let _blue = black.2;
    let _subject = AlwaysEqual;
    println!("The value of user2 is: {:?}", user2);
    dbg!("The value of user2 is: {:?}", &user2);
    print!("The value of user2 is: {}\n", user2.stringify());
    let _user3 = user2.clone();

    // enumeration
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    println!("The value of four is: {:?}", four);
    println!("The value of six is: {:?}", six);
    let home = IpAddr::V4(String::from("127.0.0.1"));
    let loopback = IpAddr::V6(String::from("::1"));
    println!("The value of home is: {:?}", home);
    println!("The value of loopback is: {:?}", loopback);
    print!("The value of home is: {}\n", value_of_ip_addr(home));
    // The Option<T> enum
    let _some_number: Option<i32> = Some(5);
    let _absent_number: Option<i32> = None;
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        println!("The maximum is configured to be {max}");
    } else {
        println!("The maximum is not configured");
    }

    // modules
    garden::vegetables::asparagus::grow_asparagus();
    crate::garden::vegetables::asparagus::grow_asparagus();
    asparagus::grow_asparagus();

    // collections
    let _v: Vec<i32> = Vec::new();
    let _v = vec![1, 2, 3];
    let mut v = Vec::new();
    v.push(5);
    // let _third: &i32 = &v[2];    // This will panic if the index is out of bounds
    let _third: Option<&i32> = v.get(2);
    match _third {
        Some(third) => println!("The third element is: {third}"),
        None => println!("There is no third element."),
    }
    for i in &mut v {
        *i += 50;
    }
    for i in &v {
        println!("{i}");
    }
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    let team_name = String::from("Blue");
    let _score = scores.get(&team_name).copied().unwrap_or(0);  // This program handles the `Option` by calling
                                                                        // copied to get an `Option<i32>` rather than an
                                                                        // `Option<&i32>`, then `unwrap_or` to set `score`
                                                                        // to zero if `scores` doesn’t have an entry for
                                                                        // the key.
    scores.insert(String::from("Blue"), 25);    // Overwriting a value
    scores.entry(String::from("Yellow")).or_insert(50); // Adding a key and value only if the key isn’t
                                                                    // already present
    for (team_name, score) in &scores {
        println!("Team: {}, Score: {}", team_name, score);
    }
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }
    println!("{map:?}");

    // error handling
    // panic!("crash and burn");    // unrecoverable error
    let greeting_file_result = File::open("hello.txt");    // recoverable error
    let _greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {:?}", e),
            },
            _ => panic!("Problem opening the file: {:?}", error),
        },
    };
    let _greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating the file: {:?}", error);
            })
        } else {
            panic!("Problem opening the file: {:?}", error);
        }
    });

    // smart pointers
    let b = Box::new(5);
    println!("b = {b}");
    enum _List {
        Cons(i32, Box<_List>),   // ecursive type `List` has infinite size so we need to use a `Box` pointer here
        Nil,
    }
    assert_eq!(5, *b);
    struct MySP<T: Display>(T);
    impl<T: Display> MySP<T> {
        fn new(x: T) -> MySP<T> {
            MySP(x)
        }
    }
    impl<T: Display> Deref for MySP<T> {
        type Target = T;
        fn deref(&self) -> &Self::Target {
            &self.0
        }
    }
    impl<T: Display> Drop for MySP<T> {
        fn drop(&mut self) {    // Rust doesn’t let us call `drop` explicitly, because Rust would still automatically
                                // call `drop` on the value at the end of `main`.
            println!("Droping MySP with data `{}`!", self.0);
        }
    }
    {
        let x = 5;
        let y = MySP::new(x);
        assert_eq!(5, *y);
    }
    enum List {
        Cons(i32, Rc<List>),
        Nil
    }
    use List::{Cons, Nil};
    {
        let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
        println!("count after creating a = {}", Rc::strong_count(&a));
        let b = Cons(3, Rc::clone(&a));
        println!("count after creating b = {}", Rc::strong_count(&a));
        {
            let _c = Cons(4, Rc::clone(&a));
            println!("count after creating c = {}", Rc::strong_count(&a));
        }
        println!("count after c goes out of scope = {}", Rc::strong_count(&a));
        let _ = match b {
            Cons(num, _next) => num,
            Nil => -1
        };
    }
    {
        struct Counter {
            count: RefCell<i32>,    // Interior Mutability
        }
        fn add(c: &Counter) {
            *c.count.borrow_mut() += 1;
        }
        let c = Counter {
            count: RefCell::new(0)
        };
        add(&c);
    }
    {
        #[derive(Debug)]
        struct Node {
            value: i32,
            parent: RefCell<Weak<Node>>,        // A `Weak<T>` pointer doesnot really **own** an object.
                                                // Use `.upgrade()` to get an `Option<T>`.
            children: RefCell<Vec<Rc<Node>>>
        }
        let leaf = Rc::new(Node {
            value: 3,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![])
        });
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)])
        });
        *leaf.parent.borrow_mut() = Rc::downgrade(&branch); // create a `Weak<Node>` reference
        println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());
        let _ = (*leaf).value;
        let _ = (*leaf).children;
    }

    // concurrency
    let _handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });
    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }
    // hi number 1 from the main thread!
    // hi number 1 from the spawned thread!
    // hi number 2 from the main thread!
    // hi number 2 from the spawned thread!
    // hi number 3 from the main thread!
    // hi number 3 from the spawned thread!
    // hi number 4 from the main thread!
    // hi number 4 from the spawned thread!
    // hi number 5 from the spawned thread!
    // 
    // Use `_handle.join().unwrap()` to make sure the spawned thread finishes before `main` exits.
    {
        let v = vec![1, 2, 3];
        let handle = thread::spawn(move || {    // By adding the move keyword before the closure, we force
                                                                // the closure to take ownership of the values it’s using
                                                                // rather than allowing Rust to infer that it should borrow
                                                                // the values.
            println!("Here's a vector: {v:?}");
        });
        handle.join().unwrap();
    }
    {
        let (tx, rx) = mpsc::channel(); // Abbreviations for transmitter and receiver
        thread::spawn(move || {
            let val = String::from("hi");
            tx.send(val).unwrap();
        });
        let received = rx.recv().unwrap();
        println!("Got: {received}");
    }
    {
        // share a value between multiple threads using `Mutex<T>`
        let counter = Arc::new(Mutex::new(0));  // `Arc<T>` is a type like `Rc<T>` that is safe to use
                                                                        // in concurrent situations
        let mut handles = vec![];
        for _ in 0..10 {
            let counter = Arc::clone(&counter);  
            let handle = thread::spawn(move || {
                let mut num = counter.lock().unwrap();
                *num += 1;
            });
            handles.push(handle);
        }
        for handle in handles {
            handle.join().unwrap();
        }
        println!("Result: {}", *counter.lock().unwrap());
    }


    Ok(())
}

// Function definitions are also statements
fn another_function(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}

fn five() -> i32 {
    5
}

fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{}", some_string);
} // Here, some_string goes out of scope and `drop` is called. The backing memory is freed.

// This function takes a String and returns a String.
fn takes_and_gives_back(a_string: String) -> String { // a_string comes into scope
    a_string  // a_string is returned and moves out to the calling function
}

fn calculate_length(s: &String) -> usize {  // s is a reference to a String
                                            // You can also use `s: mut &String` to make the reference mutable
    return s.len();
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

// Rust does include functionality to print out debugging information, but we have to explicitly opt in to make that
// functionality available for our struct. To do that, we add the outer attribute `#[derive(Debug)]` just before the
// struct definition.
#[derive(Debug)]
struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

impl User {
    fn stringify(&self) -> String {
        format!(
            "User {{ active: {}, username: {}, email: {}, sign_in_count: {} }}",
            self.active, self.username, self.email, self.sign_in_count
        )
    }
    fn clone(&self) -> User {
        User {
            active: self.active,
            username: self.username.clone(),
            email: self.email.clone(),
            sign_in_count: self.sign_in_count,
        }
    }
}

struct Color(i32, i32, i32);

// You can also define structs that don’t have any fields! These are called unit-like structs because they behave similarly
// to `()`, the unit type. Unit-like structs can be useful when you need to implement a trait on some type but don’t have
// any data that you want to store in the type itself.
struct AlwaysEqual;

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,   // field init shorthand
        email,
        sign_in_count: 1,
    }
}

#[derive(Debug)]
enum IpAddrKind {
    V4,
    V6,
}

#[derive(Debug)]
enum IpAddr {   // We can put data directly into each variant of an enum.
    V4(String), // We can also use structs as the data types in each variant like `Move { x: i32, y: i32 },`
    V6(String),
}

fn value_of_ip_addr(ip_addr: IpAddr) -> String {
    match ip_addr {
        IpAddr::V4(addr) => format!("IPv4 address: {}", addr),
        IpAddr::V6(addr) => format!("IPv6 address: {}", addr),
    }
}

pub fn read_username_from_file() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;   // The `?` operator can be used in functions that
                                                                    // return `Result`.
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;   // If the value of the Result is an `Err`, the `?` operator will
                                                        // return the error from the function it’s used in. Otherwise, it
                                                        // unwraps the value inside the `Ok` variant. The `?` operator is
                                                        // essentially a shortcut for a match expression that handles the
                                                        // `Ok` and `Err` cases.
    Ok(username)
}

// generic types
pub fn largest<T: PartialOrd>(list: &[T]) -> &T {   // `PartialOrd` is a trait that allows for comparison of values.
                                                    // Use `+` to specify multiple trait bounds.
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn _some_function<T, U>(_t: &T, _u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    42
}

// traits
pub trait Summary {
    fn summarize(&self) -> String;
    // use default implementation to provide a default behavior for the trait method
    fn summarize_default(&self) -> String {
        String::from("(Read more...)")
    }
    fn search<'a>(_query: &str, _contents: &'a str) -> Vec<&'a str> {
        unimplemented!();
    }
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

pub struct Pair<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pair<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    pub fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}

// lifetimes
pub fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { // When we specify the lifetime parameters in this function signature,
                                                    // we’re not changing the lifetimes of any values passed in or returned.
                                                    // Rather, we’re specifying that the borrow checker should reject any
                                                    // values that don’t adhere to these constraints.
    if x.len() > y.len() { x } else { y }
}

// tests
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] // The `#[test]` attribute indicates that this is a test function.
            // Running `cargo test` will build your library in test mode and run the test functions.
            // Add `#[ignore]` to a test function to prevent it from running unless you specifically ask for it.
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
