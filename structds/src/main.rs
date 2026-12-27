struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn main() {
    println!("Hello, world!");
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };
    user1.email = String::from("anotheremail@example.com"); // if we use let mut user1

    // new user with same values as user1
    let user2 = User {
        email: String::from("another@example.com"),
        ..user1
    };
    // we can no longer use user1 after creating user2 
    // because the String in the username field of user1 was moved into user2. 
    // If we had given user2 new String values for both email and username,
    //  and thus only used the active and sign_in_count values from user1, 
    // then user1 would still be valid after creating user2. 
    // Both active and sign_in_count are types that implement the Copy trait, 
    // so the behavior we discussed in the “Stack-Only Data: Copy” section would apply.
    //  We can also still use user1.email in this example, because its value was not moved out of user1.
    println!("User1 username: {}", user1.username); // error
    println!("User2 active: {}", user2.active); // works fine

}
// shorthand
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username,  // same as username: username
        email,
        sign_in_count: 1,
    }

}

// tuple as struct
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

fn main() {
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);
    // destructuring
    let Color(r, g, b) = black;
}

// unit like struct
struct AlwaysEqual;

fn main() {
    let subject = AlwaysEqual;
}


// Let’s try it! The println! macro call will now look like println!("rect1 is {rect1:?}");. Putting the specifier :? inside the curly brackets tells println! we want to use an output format called Debug. The Debug trait enables us to print our struct in a way that is useful for developers so that we can see its value while we’re debugging our code.
#[derive(Debug)] // this line is required to print the struct with {:?}
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!("rect1 is {rect1:?}");
    println!("rect1 is {:#?}", rect1); // pretty print
}


// !dbg : prints to stderr, prints line no. and file name too

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale), // takes ownership and then returns the value
        height: 50,
    };

    dbg!(&rect1);
}

// methods

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    // name of the method is same as the name int the struct
    fn width(&self) -> bool {
        self.width > 0
    }

}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area()
    );
}
impl Rectangle {
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
} // these are associated functions because they are associated with the struct, but they’re not methods because they don’t have self as their first parameter. We call associated functions using the :: syntax, like this: let sq = Rectangle::square(3);. This is similar to how we’ve used :: to namespace items, such as io::stdin and String::from.
// multiple impl blocks are allowed for a struct
