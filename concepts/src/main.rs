// let and const
fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x=6;
    println!("The value of x is: {x}");

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
}

// shadowing
fn main() {
    let  x = 5;

    let x = x + 1;

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
    }

    println!("The value of x is: {x}");

    // also shadowing can be used to change the type of a variable
    let spaces = "   ";
    let spaces = spaces.len();
    //but if we use mut we cannot change the type of a variable
    
}

// data types
// scalar types : integer, floating-point, boolean, character
// compound types : tuples : fixed length-multiple types-access elemets by tup.0,tup.1 or by let(x,y)=tup - unit tuple
//                  arrays : fixed length-multiple elements of same type-access elemets by arr[0],arr[1] or by let [x,y,z]=arr

// functions
// we use snake case for function names (std)

fn main() {
    print_labeled_measurement(5, 'h');
}

fn print_labeled_measurement(value: i32, unit_label: char) {
    println!("The measurement is: {value}{unit_label}");
}
// Statements are instructions that perform some action and do not return a value.
// Expressions evaluate to a resultant value.

fn main() {
    let y = {
        let x = 3;
        x + 1 // the semicolon here makes this a statement, so it does not return a value
    };

    println!("The value of y is: {y}");
}
// let y=6 is a statement , fuction def is a staement 
// Calling a function is an expression. Calling a macro is an expression. A new scope block created with curly brackets is an expression
fn five() -> i32 {
    5
}

fn main() {
    let x = five();

    println!("The value of x is: {x}");
}
// can use return keyword to return a value from a function, but it is idiomatic to omit it and use an expression instead

// control flow
fn main() {
    let number = 6;

    if number % 4 == 0 {
        println!("number is divisible by 4");
    } else if number % 3 == 0 {
        println!("number is divisible by 3");
    } else if number % 2 == 0 {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, or 2");
    }
}
fn main() {
    let condition = true;
    let number = if condition { 5 } else { 6 };

    println!("The value of number is: {number}");
}
// loop
fn main() {
    let mut counter = 0;

    let result = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("The result is {result}");
}
// loop labels
fn main() {
    let mut count = 0;
    'counting_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'counting_up;
            }
            remaining -= 1;
        }

        count += 1;
    }
    println!("End count = {count}");
}

// while
fn main() {
    let mut number = 3;

    while number != 0 {
        println!("{number}!");

        number -= 1;
    }

    println!("LIFTOFF!!!");
}

// for

fn main() {
    let a = [10, 20, 30, 40, 50];

    for element in a {
        println!("the value is: {element}");
    }
    for number in (1..10).rev() {
        println!("{number}!");
    }
}

