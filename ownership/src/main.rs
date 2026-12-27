// strings

fn main() {
    let s=String::from("hello world"); // hardcoded string literal is immutable and stored in the binary of the program

    let mut s1=String::from("hello"); // heap allocated string
    s1.push_str(" world");
    println!("{s1}");
    // The memory is automatically returned once the variable that owns it goes out of scope.
}

fn main(){
    let mut x=5;
    let mut y=x;
    x=6;
    println!("x={x} & y={y}");

    let mut s1=String::from("hello");
    let mut s2=s1; // move:ownership is moved from s1 to s2, s1 is no longer valid
    // s1.push_str(" world"); 
    // println!("s1={s1} & s2={s2}"); // this would cause a compile error
    s2=s1.clone(); // deep copy:ownership is copied from s1 to s2, both are valid
    
    let mut s = String::from("hello");
    s = String::from("ahoy");

    println!("{s}, world!"); // rust will drop the memory allocated for the first string when it is reassigned to the second string, so there is no memory leak

}

fn main() {
    let s = String::from("hello");  // s comes into scope

    takes_ownership(s);             // s's value moves into the function...
                                    // ... and so is no longer valid here

    let x = 5;                      // x comes into scope

    makes_copy(x);                  // Because i32 implements the Copy trait,
                                    // x does NOT move into the function,
                                    // so it's okay to use x afterward.

} // Here, x goes out of scope, then s. However, because s's value was moved,
  // nothing special happens.

fn takes_ownership(some_string: String) { // some_string comes into scope
    println!("{some_string}");
} // Here, some_string goes out of scope and `drop` is called. The backing
  // memory is freed.

fn makes_copy(some_integer: i32) { // some_integer comes into scope
    println!("{some_integer}");
} // Here, some_integer goes out of scope. Nothing special happens.



fn main() {
    let s1 = gives_ownership();        // gives_ownership moves its return
                                       // value into s1

    let s2 = String::from("hello");    // s2 comes into scope

    let s3 = takes_and_gives_back(s2); // s2 is moved into
                                       // takes_and_gives_back, which also
                                       // moves its return value into s3
} // Here, s3 goes out of scope and is dropped. s2 was moved, so nothing
  // happens. s1 goes out of scope and is dropped.

fn gives_ownership() -> String {       // gives_ownership will move its
                                       // return value into the function
                                       // that calls it

    let some_string = String::from("yours"); // some_string comes into scope

    some_string                        // some_string is returned and
                                       // moves out to the calling
                                       // function
}

// This function takes a String and returns a String.
fn takes_and_gives_back(a_string: String) -> String {
    // a_string comes into
    // scope

    a_string  // a_string is returned and moves out to the calling function
}



fn main() {
    let s1 = String::from("hello");

    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len(); // len() returns the length of a String

    (s, length)
}

// reference
fn main() {
    let s1 = String::from("hello");

    let len = calculate_length(&s1); // owner is s1
     // we are borrowing

    println!("The length of '{s1}' is {len}.");
    mut_string(&mut s1); // we are borrowing mutably
}

fn calculate_length(s: &String) -> usize {
    s.push_str(" world"); // this would cause a compile error because we are trying to modify the borrowed value
    s.len()
}
fn mut_string(s: &mut String) { // need the original owner to be mutable to be able to borrow mutably
    s.push_str(" world"); 
    println!("{s}");
}
// if you have a mutable reference to a value, you can have no other references to that value. until the first one is used in println we cannot have another mutable reference to it. This is to prevent data races at compile time.

// As always, we can use curly brackets to create a new scope, allowing for multiple mutable references, just not simultaneous ones:

let mut s = String::from("hello");

{
    let r1 = &mut s;
} // r1 goes out of scope here, so we can make a new reference with no problems.

let r2 = &mut s;

// We also cannot have a mutable reference while we have an immutable one to the same value.
//  If you have a reference to some data, the compiler will ensure that the data will not go out of scope before the reference to the data does

// slicing

fn main() {
    let mut s = String::from("hello world");

    let word = first_word(&s); 

    println!("The first word is: {word}");

    s.clear(); 
    //  now word has no meaning but still can be used
}
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();
    println!("{bytes:?}");
    println!("{}",b' ');

    for (i, &item) in bytes.iter().enumerate() {

        if item == b' ' {
            return i;
        }
    }
    s.len()
}

// string slices
fn main() {
    let mut s = String::from("hello world");

    let hello = &s[0..5]; // or let hello = &s[..5]; // or  let hello = &s[0..=4]; // or  let hello = &s[..=4];
    let world = &s[6..11]; // or let world = &s[6..]; // or let world = &s[6..=10]; // or let world = &s[6..];
    println!("Hello: {hello}, World: {world}");
}
// &str and String are different types. String is a growable, heap-allocated data structure, while &str is an immutable reference to a string slice.

// use of slicing
// let a = [1, 2, 3, 4, 5];

// let slice = &a[1..3];

// assert_eq!(slice, &[2, 3]); // slice has type &[i32]