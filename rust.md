# Rust Programming Language

Rust is a systems programming language focused on speed, memory safety, and parallelism. It was designed to provide a safe and concurrent programming environment while maintaining performance comparable to C and C++. Rust achieves memory safety without needing a garbage collector, using a system of ownership with rules that the compiler checks at compile time.

Rust is known for its strong type system, zero-cost abstractions, and powerful concurrency features. It is often used in scenarios where performance and reliability are critical, such as in operating systems, game engines, and web servers.

## Key Features of Rust
- **Ownership and Borrowing**: Rust's unique ownership model ensures memory safety without a garbage collector. Variables have ownership, and the compiler enforces borrowing rules to prevent data races, use-after-free, and other memory bugs.

- **Memory Safety Without Garbage Collection**: Rust manages memory automatically through its ownership model. This prevents common bugs like null pointer dereferencing, dangling pointers, and buffer overflows, without runtime overhead.

- ** Zero-Cost Abstractions**: Rust provides high-level programming constructs (like iterators, traits, and closures) that compile down to highly efficient machine code, with no runtime cost..

- **Concurrency**: Rust's type system and ownership model make it easier to write safe concurrent code. The language includes powerful concurrency primitives such as threads, channels, and async/await, while preventing data races at compile time.

- **Pattern Matching**: Rust features powerful pattern matching with the match expression, enabling concise and expressive handling of enums, structs, and complex data structures.

# Writing and Running Rust code
- **Extensions**: Rust sources files typically have the `.rs` extension.

- **FileName**: The main file of a Rust project is usually named `main.rs` or `lib.rs` for libraries.

let's look at a simple Rust program:
```rust
fn main() {
    println!("Hello, world!");
}
```

# Cargo
Cargo is Rust’s build system and package manager. Most Rustaceans use this tool to manage their Rust projects because Cargo handles a lot of tasks for you, such as building your code, downloading the libraries your code depends on, and building those libraries. (We call the libraries that your code needs dependencies.)

# Creating a New Project with Cargo
To create a new Rust project using Cargo, you can use the following command in your terminal:

```cmd
cargo new my_project_name
```
This command creates a new directory named `my_project_name` with the following structure:

```
# Difference between String::new and String::from
- `String::new()` creates an empty `String` instance, while `String::from("text")` creates a `String` from a string literal. The former is used when you want to start with an empty string, and the latter is used when you have a specific string value to convert into a `String`.
-Memory Management: `String::new()` allocates memory for an empty string, while `String::from("text")` allocates memory for the string literal "text". The memory management is handled automatically by Rust's ownership system, ensuring that the memory is freed when the `String` goes out of scope.
```

-> &varialbe: This is a reference to a variable, allowing you to borrow its value without taking ownership. It is used to access the value without transferring ownership, which is useful for functions that need to read data without modifying it.

# Data Types
 Rust has a strong and static Type System, which means that the type of every variable must be known at compile time. This helps catch errors early and ensures that the code behaves as expected.

# Data Types in Rust
 - Scalar Types
 - Compound Types

 ## Scalar Types
 Scalar Types represent a single value. Rust has four primary scalar types: integers, floating-point numbers, booleans, and characters.

### Integer Types
Rust provides several integer types, which can be signed or unsigned. The size of the integer types can vary, and they are defined by their bit width (e.g., `i8`, `u16`, `i32`, etc.).

additionally, Rust supports the `isize` and `usize` types, which are pointer-sized integers that depend on the architecture (32-bit or 64-bit).

## Compound Types
Compound types can group multiple values into one type. Rust has two primitive compound types: tuples and arrays.

### Tuples
A tuple is a general way of grouping together a number of values with a variety of types into one compound type. Tuples have a fixed length: once declared, they cannot grow or shrink in size.

We create a tuple by writing a comma-separated list of values inside parentheses. Each position in the tuple has a type, and the types of the different values in the tuple don’t have to be the same. We’ve added optional type annotations in this example:
```rust
let tuple:(i32,f64,bool) = (500,5.4,true);
let (x,y,z) = tuple; // Destructuring the tuple

let five_hundred = tuple.0; // Accessing the first element
let five_point_four = tuple.1; // Accessing the second element
```
Note that tuples can contain different types, and you can access their elements using indexing (e.g., `tuple.0` for the first element).

### Array Types
Another way to have a collection of multiple values is with an array. Unlike a tuple, every element of an array must have the same type. Unlike arrays in some other languages, arrays in Rust have a fixed length.

```rust
    let a = [1,32,3,4,56,3];
    let b: [i32; 5] = [1, 2, 3, 4, 5]; // An array of i32 with a fixed size of 5
    let first = a[0]; // Accessing the first element of the array

```

### Functions
Functions are prevalent in Rust code. You’ve already seen one of the most important functions in the language: the main function, which is the entry point of many programs. You’ve also seen the fn keyword, which allows you to declare new functions.

Rust code uses snake case as the conventional style for function and variable names, in which all letters are lowercase and underscores separate words. Here’s a program that contains an example function definition:

#### Parameter and Return Types
```rust
fn main() {
    let result = add(5, 10); // 5, and 10 are arguments passed to the function
    println!("The sum is: {}", result);
}
```

Functions can return values to the code that calls them. We don’t name return values, but we must declare their type after an arrow (->). In Rust, the return value of the function is synonymous with the value of the final expression in the block of the body of a function. You can return early from a function by using the return keyword and specifying a value, but most functions return the last expression implicitly. Here’s an example of a function that returns a value
```rust
fn five() -> i32 {
    5
}

fn main() {
    let x = five();

    println!("The value of x is: {x}");
}

```

# Statements and Expressions
In Rust, there is a distinction between statements and expressions.

- **Statements** are instructions that perform some action but do not return a value. For example, variable declarations and function calls are statements.
Example: let y =5; 

- **Expressions** evaluate to a value and can be used in places where a value is expected. For example, arithmetic operations and function calls that return a value are expressions.
Example: let = x = 5 + 10; // This is an expression that evaluates to 15

# Control Flow
Control flow in Rust allows you to execute different parts of your code based on conditions. The primary control flow constructs in Rust are `if`, `else`, and `match`.
## If Expressions

``` rust 
   fn main(){
     let number = 5;

     if number < 10 {
         println!("The number is less than 10");
     } else if number == 10 {
         println!("The number is equal to 10");
     } else {
         println!("The number is greater than 10");
     }>
   }
```
The condition to an if-expression must be a boolean. Rust does not have a concept of "truthy" or "falsy" values; only the boolean type can be used in conditions. If you want to use a value of another type in a condition, you must explicitly convert it to a boolean.


## Loops
Rust provides several ways to perform loops, including `loop`, `while`, and `for` loops.
### Loop 
```rust
fn main() {
    let mut count = 0;

    loop {
        count += 1;
        println!("Count: {}", count);

        if count == 5 {
            break; // Exit the loop when count reaches 5
        }
    }
}


### While Loop
```rust
fn main() {
    let mut count = 0;

    while count < 5 {
        count += 1;
        println!("Count: {}", count);
    }
}
```

### For Loop
```rust
fn main() {
    let numbers = [1, 2, 3, 4, 5];

    for number in numbers{
        println!("Number: {}", number);
    }
}
```
## Ownership
Ownership is a central concept in Rust that enables memory safety without needing a garbage collector. It controls how memory is managed, ensuring that data is only accessible where it makes sense and is automatically cleaned up when no longer needed.

### Ownership Rules
1. Each value in Rust has a variable that is its **owner**.

``` rust
fn main() {
    let s = String::from("hello"); // s owns the String
    // use s here
} // s goes out of scope, and the String is dropped (memory freed)

```
2. A value can only have one owner at a time. When ownership is transferred, the previous owner can no longer access the value.

``` rust

fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // s1 is moved to s2

    // println!("{}", s1); // Error: s1 is no longer valid
}
```
3. When the owner goes out of scope, Rust automatically cleans up the value, freeing the memory.

### Borrowing
Borrowing allows you to temporarily use a value without taking ownership of it. This is done using references, which are denoted by the `&` symbol.

-> Immutable Borrowing
When you borrow a value immutably, you can read it but not modify it. Multiple immutable borrows are allowed at the same time.

-> Mutable Borrowing
When you borrow a value mutably, you can modify it, but only one mutable borrow is allowed at a time. This prevents data races and ensures safety.

```rust
fn main() {
    let s = String::from("hello");

    print_string(&s); // Borrowing s immutably
    // s is still valid here
}

fn print_string(s: &String) {
    println!("{}", s);
}
```

```rust
fn main() {
    let mut s = String::from("hello");
    change_string(&mut s);
    println!("{}", s);
}

fn change_string(s: &mut String) {
    s.push_str(", world");
}
```

### Data Race
A Data race happens when:
1. Two or more pointers access the same memory location at the same time.
2. At least one of them is writing,
3. And the operation are not synchronized.

This can lead to undedfined behavior in many languages- such as unexpected crashes or corrupted memory - especially in concurrent code.

Rust prevents data races at compile time by enforcing strict borrowing rules. You can have either multiple immutable references or one mutable reference to a value at a time, but not both simultaneously.

### Frame
A Frame is a mapping from variable to values within a single scope, such as a function or a block of code. Each time a function is called, a new frame is created on the stack, containing the variables and their values for that function call.

When the function returns, its frame is popped off the stack, and the memory used by its variables is automatically freed.