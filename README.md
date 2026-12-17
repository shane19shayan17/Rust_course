# Rust Variables --- Learning Notes & Cheat Sheet

> A practical, example-first reference for learning how Rust stores,
> names, prints, and scopes values.

**Language:** Rust\
**Topic:** Variables and bindings\
**Suggested file name:** `01-variables.md`

------------------------------------------------------------------------

## Table of Contents

1.  [Defining Variables](#1-defining-variables)
2.  [Printing Variables](#2-printing-variables)
3.  [Data Types](#3-data-types)
4.  [Type Aliases](#4-type-aliases)
5.  [Type Suffixes](#5-type-suffixes)
6.  [Mutability](#6-mutability)
7.  [Scopes of Variables](#7-scopes-of-variables)
8.  [Constants](#8-constants)
9.  [Shadowing](#9-shadowing)
10. [Getting Input with `read_line`](#10-getting-input-with-read_line)
11. [Reading Numbers with `trim()` and `parse()`](#11-reading-numbers-with-trim-and-parse)
12. [Splitting a String](#12-splitting-a-string)
13. [Boolean Operators](#13-boolean-operators)
14. [The `panic!` Macro](#14-the-panic-macro)
15. [Quick Review](#quick-review)

------------------------------------------------------------------------

## 1. Defining Variables

### Explanation

In Rust, a variable is introduced with the `let` keyword. A `let`
statement creates a **binding** between a name and a value.

Rust usually infers the type from the value, so you do not always need
to write it. You can also specify the type explicitly with a type
annotation.

**General syntax:**

``` rust
let variable_name = value;
let variable_name: Type = value;
```

By default, a binding is **immutable**. This means that after assigning
a value, you cannot assign a different value to the same binding unless
you declare it with `mut` (covered in Section 6).

### Example

``` rust
fn main() {
    let robot_name = "Auriga";
    let wheel_count: u8 = 4;
    let speed = 2.5;

    println!("Robot: {robot_name}");
    println!("Wheels: {wheel_count}");
    println!("Speed: {speed} m/s");
}
```

### Exercises

1.  Declare variables for a student's name, age, and grade. Choose
    suitable types and print their values.
2.  Declare a variable named `temperature` with an explicit `f64` type
    annotation and assign it a value. Then declare another `f64`
    variable using type inference.

### Main reference

-   [The Rust Book --- Variables and
    Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)

------------------------------------------------------------------------

## 2. Printing Variables

### Explanation

Rust uses the `println!` macro to print text to the terminal. The `!`
indicates that `println!` is a **macro**, not an ordinary function.

The most common formatting placeholders are:

  Placeholder   Purpose
  ------------- -------------------------------------
  `{}`          Display formatting (`Display`)
  `{:?}`        Debug formatting (`Debug`)
  `{:#?}`       Pretty, multi-line debug formatting

You can also use **captured identifiers**: if a variable is named inside
the format string, Rust can use the variable with that name.

For custom types, `{:?}` requires the type to implement the `Debug`
trait. A simple way to request this for many custom structs is
`#[derive(Debug)]`.

### Example

``` rust
fn main() {
    let language = "Rust";
    let year = 2015;
    let is_fun = true;

    // Captured identifiers
    println!("I am learning {language}.");

    // Positional formatting
    println!("Language: {}, first stable release: {}", language, year);

    // Debug formatting
    println!("Is Rust fun? {is_fun:?}");
}
```

### Exercises

1.  Declare variables for a product's name, price, and quantity. Print
    all three in one sentence using captured identifiers.
2.  Create a tuple containing a device name and its numeric ID. Print
    the tuple with `{:?}`.

### Main reference

-   [Rust Standard Library ---
    `println!`](https://doc.rust-lang.org/std/macro.println.html)
-   [The Rust Book --- Printing with
    `println!`](https://doc.rust-lang.org/book/ch01-02-hello-world.html)

------------------------------------------------------------------------

## 3. Data Types

### Explanation

Rust is a **statically typed** language: every value has a type known at
compile time. The compiler often infers a type, but you can provide an
annotation when needed.

Rust's built-in types are commonly grouped into two categories:

#### Scalar types

A scalar type represents a single value.

  ------------------------------------------------------------------------------
  Category                Types                   Example
  ----------------------- ----------------------- ------------------------------
  Signed integers         `i8`, `i16`, `i32`,     `let temperature: i32 = -5;`
                          `i64`, `i128`, `isize`  

  Unsigned integers       `u8`, `u16`, `u32`,     `let count: u32 = 12;`
                          `u64`, `u128`, `usize`  

  Floating-point          `f32`, `f64`            `let ratio: f64 = 0.75;`

  Boolean                 `bool`                  `let enabled: bool = true;`

  Character               `char`                  `let symbol: char = 'R';`
  ------------------------------------------------------------------------------

-   Signed integers can represent negative and positive whole numbers.
-   Unsigned integers represent zero and positive whole numbers.
-   `isize` and `usize` are pointer-sized integer types.
-   `f32` and `f64` represent floating-point numbers; `f64` is commonly
    used by default for decimal literals.
-   A Rust `char` is a Unicode scalar value and uses single quotes, such
    as `'A'` or `'م'`. A string literal uses double quotes.

#### Compound types

Compound types group multiple values.

**Tuple:** stores a fixed number of values that may have different
types.

``` rust
let robot: (&str, u8, f32) = ("Auriga", 4, 2.5);
```

Access tuple elements with dot notation and a zero-based index:

``` rust
let robot_name = robot.0;
```

**Array:** stores a fixed number of values of the same type.

``` rust
let motor_pins: [u8; 4] = [2, 3, 4, 5];
```

Access an array element with square brackets:

``` rust
let first_pin = motor_pins[0];
```

### Example

``` rust
fn main() {
    // Scalar types
    let distance: f64 = 12.5;
    let attempts: u32 = 3;
    let connected: bool = true;
    let initial: char = 'A';

    // Compound types
    let position: (f32, f32, f32) = (1.0, 2.0, 3.0);
    let sensor_values: [i16; 3] = [120, 135, 128];

    println!("Distance: {distance}");
    println!("Attempts: {attempts}");
    println!("Connected: {connected}");
    println!("Initial: {initial}");
    println!("X position: {}", position.0);
    println!("First sensor: {}", sensor_values[0]);
}
```

### Exercises

1.  Create variables for a signed integer, an unsigned integer, a
    floating-point value, a Boolean, and a character. Give each variable
    an explicit type.
2.  Create a tuple representing a 2D point and an array containing five
    sensor readings. Print the second coordinate and the third sensor
    reading.

### Main reference

-   [The Rust Book --- Data
    Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
-   [Rust by Example ---
    Primitives](https://doc.rust-lang.org/rust-by-example/primitives.html)

------------------------------------------------------------------------

## 4. Type Aliases

### Explanation

A **type alias** gives another name to an existing type. Define one with
the `type` keyword:

``` rust
type NewName = ExistingType;
```

A type alias does **not** create a new, distinct type. It is another
name for the same type. This can make long or domain-specific type names
easier to read.

For example, `type Meters = f64;` makes `Meters` an alternative name for
`f64`. The compiler still treats a `Meters` value as an `f64`.

### Example

``` rust
type Meters = f64;
type SensorId = u32;

fn main() {
    let distance: Meters = 12.8;
    let sensor_id: SensorId = 42;

    println!("Distance: {distance} meters");
    println!("Sensor ID: {sensor_id}");
}
```

### Exercises

1.  Create a type alias named `Celsius` for `f64`. Use it for a
    temperature variable and print the value.
2.  Create aliases named `UserId` (`u64`) and `Voltage` (`f32`). Declare
    one variable of each alias and print them.

### Main reference

-   [The Rust Reference --- Type
    aliases](https://doc.rust-lang.org/reference/items/type-aliases.html)

------------------------------------------------------------------------

## 5. Type Suffixes

### Explanation

A **type suffix** explicitly specifies the type of a numeric literal.
Write the suffix immediately after the number.

For example:

``` rust
let count = 10_u32;
let ratio = 0.5_f64;
```

The suffix tells the compiler which numeric type to use, even when the
variable itself has no type annotation.

Type suffixes are useful when: - A numeric literal could reasonably fit
more than one type. - You want to make the intended type obvious. - An
operation requires operands to have compatible types.

Rust does not automatically mix numeric types in arithmetic. Convert
values explicitly when necessary.

### Example

``` rust
fn main() {
    let small_number = 25_u8;
    let large_number = 1_000_u32;
    let motor_speed = 1500.0_f32;

    println!("Small number: {small_number}");
    println!("Large number: {large_number}");
    println!("Motor speed: {motor_speed}");
}
```

Underscores can improve readability in numeric literals. For example,
`1_000` has the same numeric value as `1000`.

### Exercises

1.  Declare an unsigned 8-bit integer with the value `200` and a 64-bit
    floating-point value with the value `3.14159`, using suffixes rather
    than type annotations.
2.  Declare `10_u32` and `5_u32`, add them, and print the result. Then
    try changing one operand to `u64` and observe the compiler error.

### Main reference

-   [The Rust Reference --- Numeric
    literals](https://doc.rust-lang.org/reference/expressions/literal-expr.html)

------------------------------------------------------------------------

## 6. Mutability

### Explanation

In Rust, variables are **immutable by default**. After a normal `let`
binding is initialized, you cannot assign a new value to it.

Use the `mut` keyword when you need to change the value associated with
a binding:

``` rust
let mut counter = 0;
counter = 1;
```

This default encourages safer code: values do not change unexpectedly.
Mutability applies to the binding itself; it is separate from concepts
such as interior mutability, which are more advanced.

### Example

``` rust
fn main() {
    let robot_name = "Auriga";
    // robot_name = "Other"; // Error: binding is immutable

    let mut battery_level = 80;
    println!("Before charging: {battery_level}%");

    battery_level = 100;
    println!("After charging: {battery_level}%");
}
```

### Exercises

1.  Declare an immutable variable named `max_speed`. Try assigning a new
    value to it, then observe the compiler's error. Remove the invalid
    assignment so the program compiles.
2.  Declare a mutable variable named `counter`, initialize it to `0`,
    increase it three times, and print its final value.

### Main reference

-   [The Rust Book --- Variables and
    Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)

------------------------------------------------------------------------

## 7. Scopes of Variables

### Explanation

A **scope** is a region of code in which a variable binding is valid and
can be used. In Rust, curly braces `{}` commonly introduce a new block
scope.

A variable declared inside a block is not accessible outside that block.
When execution leaves the block, its local bindings go out of scope.

A block can also evaluate to a value. Its final expression (the last
expression without a semicolon) becomes the block's result.

### Example

``` rust
fn main() {
    let outer_value = 10;

    {
        let inner_value = 20;
        println!("Inside block: {outer_value}");
        println!("Inside block: {inner_value}");
    }

    println!("Outside block: {outer_value}");
    // println!("{inner_value}"); // Error: not in this scope

    let result = {
        let a = 5;
        let b = 7;
        a + b // No semicolon: this is the block's value
    };

    println!("Block result: {result}");
}
```

### Exercises

1.  Declare a variable outside a block and another variable inside it.
    Print both inside the block, then print only the outer variable
    after the block.
2.  Create a block that declares two integers and returns their product
    as its final expression. Store the block's result in a variable and
    print it.

### Main reference

-   [The Rust Book --- Scope and
    Shadowing](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#scope)

------------------------------------------------------------------------

## 8. Constants

### Explanation

A **constant** is a named value that is not allowed to change. Constants
are declared with `const`, and their type must always be written
explicitly.

``` rust
const MAX_SPEED: u32 = 120;
```

Important differences between constants and variables:

  ------------------------------------------------------------------------
  Feature                 `let` binding           `const`
  ----------------------- ----------------------- ------------------------
  Type annotation         Often inferred          Required

  Can be reassigned?      Only if declared `mut`  No

  Naming convention       Usually `snake_case`    Usually
                                                  `SCREAMING_SNAKE_CASE`

  Value evaluation        Normal runtime          Must be a constant
                          expressions are         expression
                          possible                
  ------------------------------------------------------------------------

Constants are evaluated at compile time. They can be declared in global
scope or inside blocks, and their values are substituted wherever they
are used.

A constant is not simply an immutable variable: `const` has its own
compile-time rules.

### Example

``` rust
const MAX_MOTOR_RPM: u32 = 3000;
const PI_APPROXIMATION: f64 = 3.14159;

fn main() {
    let wheel_radius: f64 = 0.05;
    let circumference = 2.0 * PI_APPROXIMATION * wheel_radius;

    println!("Maximum motor RPM: {MAX_MOTOR_RPM}");
    println!("Wheel circumference: {circumference} meters");
}
```

### Exercises

1.  Define a constant named `MAX_TEMPERATURE` with type `f64`. Use it in
    a calculation and print the result.
2.  Define constants for the number of wheels and the maximum battery
    voltage of a robot. Use descriptive names and explicit types.

### Main reference

-   [The Rust Book ---
    Constants](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html#constants)

------------------------------------------------------------------------

## 9. Shadowing

### Explanation

**Shadowing** happens when you declare a new variable using a name that
is already in use in the current scope:

``` rust
let value = 5;
let value = value + 1;
```

The second `let` creates a new binding that hides the previous binding.
This is different from assigning a new value to a mutable variable.

Key points:

-   Shadowing uses `let` again.
-   It can be used with immutable bindings.
-   The new binding can have a different type from the previous one.
-   The previous binding is hidden by the new binding in the relevant
    scope.
-   Shadowing is not the same as `mut`: `mut` changes the value of one
    binding, while shadowing creates a new binding.

### Example

``` rust
fn main() {
    let reading = "  42  ";
    let reading = reading.trim();
    let reading: u32 = reading.parse().expect("Expected a number");

    println!("Parsed sensor reading: {reading}");
}
```

In this example, the name `reading` is reused for three bindings: a
string slice, a trimmed string slice, and finally an unsigned integer.

### Exercises

1.  Declare an immutable variable named `number` with the value `10`.
    Shadow it with a new binding that multiplies the old value by `2`.
    Print the final value.
2.  Start with a string containing a numeric value, shadow it with a
    trimmed version, and then shadow it again with the parsed integer.
    Print the integer.

### Main reference

-   [The Rust Book ---
    Shadowing](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html#shadowing)

------------------------------------------------------------------------

## 10. Getting Input with `read_line`

### Explanation

Rust reads terminal input through `std::io::stdin()`. The `read_line()` method reads one line and appends it to a mutable `String`.

It returns a `Result<usize>`: success contains the number of bytes read, while failure contains an input error. In beginner examples, `.expect()` is a convenient way to stop with a message if reading fails.

**General syntax:**

```rust
use std::io;

let mut input = String::new();
io::stdin()
    .read_line(&mut input)
    .expect("Failed to read input");
```

- `String::new()` creates an empty, growable string.
- `mut` is needed because `read_line()` modifies the string.
- `&mut input` passes a mutable reference to it.

### Example

```rust
use std::io;

fn main() {
    let mut name = String::new();

    println!("Enter your name:");
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read input");

    println!("Hello, {name}!");
}
```

### Exercises

1. Ask the user to enter their city. Read it with `read_line()` and print a welcome message.
2. Ask the user for their favorite programming language, store the input in a mutable `String`, and print it.

### Main reference

- [Rust Standard Library — `Stdin::read_line`](https://doc.rust-lang.org/std/io/struct.Stdin.html#method.read_line)
- [The Rust Book — Accepting User Input](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)

---

## 11. Reading Numbers with `trim()` and `parse()`

### Explanation

`read_line()` reads text, even when the user enters digits. To use that input as a number, convert the string:

1. `trim()` removes whitespace at the beginning and end, including the newline from pressing Enter.
2. `parse()` attempts to convert the text into the requested type.
3. `expect()` handles a failed conversion by stopping the program with a message.

**General syntax:**

```rust
let number: i32 = input.trim()
    .parse()
    .expect("Please enter a valid integer");
```

The target type must be known. A value such as `"hello"` cannot be parsed as an integer, so parsing can fail.

### Example

```rust
use std::io;

fn main() {
    let mut input = String::new();

    println!("Enter an integer:");
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let number: i32 = input.trim()
        .parse()
        .expect("Please enter a valid integer");

    println!("Your number plus 10 is: {}", number + 10);
}
```

`.expect()` is useful for simple learning examples, but it terminates the program for invalid input. Later, learn to handle errors more gracefully with `match` and `Result`.

### Exercises

1. Ask the user for two integers, parse them as `i32`, add them, and print the sum.
2. Ask for a distance in meters, parse it as `f64`, convert it to centimeters, and print the result.

### Main reference

- [Rust Standard Library — `str::trim`](https://doc.rust-lang.org/std/primitive.str.html#method.trim)
- [Rust Standard Library — `str::parse`](https://doc.rust-lang.org/std/primitive.str.html#method.parse)
- [The Rust Book — Parsing a Guess](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)

---

## 12. Splitting a String

### Explanation

The `split()` method divides a string slice into smaller pieces using a separator (called a **pattern**). It returns an iterator over those pieces, which you can process with a `for` loop or collect into a collection such as `Vec`.

Examples:
- `split(',')` separates comma-delimited values.
- `split_whitespace()` separates text by whitespace.

`split()` does not automatically trim spaces around each piece. Call `trim()` on each part if needed.

### Example

```rust
fn main() {
    let sensor_data = "12,25,31,18";

    for value in sensor_data.split(',') {
        println!("Sensor value: {value}");
    }

    let coordinates = "10.5, 20.7";
    let parts: Vec<&str> = coordinates
        .split(',')
        .map(|part| part.trim())
        .collect();

    println!("X: {}", parts[0]);
    println!("Y: {}", parts[1]);
}
```

In the second example, `map()` trims each part and `collect()` gathers the results into a `Vec<&str>`.

### Exercises

1. Split `"red,green,blue"` using the comma and print each color on a separate line.
2. Split `"12, 24, 36"`, trim each part, parse each as `i32`, and print the numbers.

### Main reference

- [Rust Standard Library — `str::split`](https://doc.rust-lang.org/std/primitive.str.html#method.split)
- [Rust Standard Library — `str::split_whitespace`](https://doc.rust-lang.org/std/primitive.str.html#method.split_whitespace)

---

## 13. Boolean Operators

### Explanation

Boolean operators compare values or combine conditions. Their results are Boolean values: `true` or `false`.

#### Comparison operators

| Operator | Meaning | Example |
|---|---|---|
| `==` | Equal to | `age == 18` |
| `!=` | Not equal to | `status != 0` |
| `>` | Greater than | `speed > 50` |
| `<` | Less than | `temperature < 80` |
| `>=` | Greater than or equal to | `score >= 60` |
| `<=` | Less than or equal to | `level <= 10` |

#### Logical operators

| Operator | Name | Meaning |
|---|---|---|
| `&&` | Logical AND | True only if both operands are true |
| `||` | Logical OR | True if at least one operand is true |
| `!` | Logical NOT | Reverses a Boolean value |

Rust also has `&` and `|`, which are bitwise AND and OR for integer values. They can operate on Boolean values too, but unlike `&&` and `||`, they always evaluate both operands. Prefer `&&` and `||` for normal conditional logic.

#### Lazy Boolean evaluation (short-circuiting)

- `A && B`: if `A` is false, Rust skips evaluating `B`.
- `A || B`: if `A` is true, Rust skips evaluating `B`.

This is called **short-circuit evaluation**. It is useful when the second condition should only be evaluated if the first condition makes it safe or necessary.

### Example

```rust
fn main() {
    let age = 20;
    let has_ticket = true;
    let temperature = 25;

    println!("Adult: {}", age >= 18);
    println!("Not 16: {}", age != 16);

    let can_enter = age >= 18 && has_ticket;
    let needs_attention = temperature < 0 || temperature > 40;
    let no_ticket = !has_ticket;

    println!("Can enter: {can_enter}");
    println!("Needs attention: {needs_attention}");
    println!("No ticket: {no_ticket}");

    // The right side is skipped when value is zero.
    let value = 0;
    let safe_to_divide = value != 0 && 100 / value > 2;
    println!("Safe to divide: {safe_to_divide}");
}
```

Because `value != 0` is false, `&&` skips the division and avoids dividing by zero.

### Exercises

1. Ask for a user's age and whether they have a ticket. Use `>=` and `&&` to determine whether they meet both conditions.
2. Create two Boolean variables and print the results of `&&`, `||`, and `!`. Then create two integers and demonstrate bitwise `&` and `|`.

### Main reference

- [The Rust Book — Comparison Operators and Conditions](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [The Rust Reference — Operator expressions](https://doc.rust-lang.org/reference/expressions/operator-expr.html)

---

## 14. The `panic!` Macro

### Explanation

The `panic!` macro stops the current thread because the program has encountered an unrecoverable error.

A panic can occur when:
- Your code explicitly calls `panic!`.
- An operation triggers a runtime panic, such as accessing an array with an out-of-range index.

Use `panic!` when the program reaches a state that should never happen and cannot reasonably continue. Do not use it as the normal way to handle expected problems such as invalid user input. For recoverable errors, Rust provides `Result` and `Option`.

**General syntax:**

```rust
panic!("An unexpected problem occurred");
```

You can include values in the message:

```rust
panic!("Invalid value: {value}");
```

### Example

```rust
fn main() {
    let battery_level = 150;

    if battery_level > 100 {
        panic!("Invalid battery level: {battery_level}%");
    }

    println!("Battery level is valid.");
}
```

When the battery level is greater than 100, the program panics and does not reach the final `println!`.

### Exercises

1. Create a variable for a motor's speed. If it exceeds a maximum allowed value, call `panic!` with a message containing the invalid speed.
2. Create an array with three values. Try accessing an index outside its valid range and observe the runtime panic. Then correct the index.

### Main reference

- [The Rust Book — Unrecoverable Errors with `panic!`](https://doc.rust-lang.org/book/ch09-01-unrecoverable-errors-with-panic.html)
- [Rust Standard Library — `panic!`](https://doc.rust-lang.org/std/macro.panic.html)

---

## Quick Review

  -----------------------------------------------------------------------
  Concept                             Remember
  ----------------------------------- -----------------------------------
  Defining variables                  Use `let`; Rust can infer the type.

  Printing                            Use `println!`; `{}` is Display and
                                      `{:?}` is Debug.

  Data types                          Rust is statically typed; know
                                      scalar and compound types.

  Type aliases                        `type Name = ExistingType;` creates
                                      an alternative name.

  Type suffixes                       Put a type suffix on a numeric
                                      literal, such as `10_u32`.

  Mutability                          Bindings are immutable unless
                                      declared with `mut`.

  Scopes                              A binding is usable only within its
                                      scope.

  Constants                           Use `const`, an explicit type, and
                                      a constant expression.

  Shadowing                           Use `let` again to create a new
                                      binding with the same name.
  -----------------------------------------------------------------------

## Useful Official Resources

-   [The Rust Programming Language --- The Rust
    Book](https://doc.rust-lang.org/book/)
-   [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
-   [The Rust Reference](https://doc.rust-lang.org/reference/)
-   [Rust Standard Library
    Documentation](https://doc.rust-lang.org/std/)

------------------------------------------------------------------------

**Learning tip:** Try every code example in a small Rust project or the
[Rust Playground](https://play.rust-lang.org/). For each exercise, first
write your own solution, then compile it and read any compiler messages
carefully.
