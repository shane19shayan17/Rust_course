use std::io::Write;

fn main() {
    // example 1.1 : Declare variables for a student's name, age, and grade. Choose suitable types and print their values
    let name: String = String::from("shayan");
    let age: i8 = 21;
    let grade: char = 'A';

    println!(
        "i am {} a student with {} old and grade {}",
        name, age, grade
    );

    // example 1.2 : Declare a variable named temperature with an explicit f64 type annotation and assign it a value. Then declare another f64 variable using type inference.
    let temperature_explicit: f64 = 25.5;
    let temperature_inference = 25.55;

    println!(
        "temperature 1 : {} and temperature 2 : {}",
        temperature_explicit, temperature_inference
    );

    // example 2.1 : Declare variables for a product's name, price, and quantity. Print all three in one sentence using captured identifiers.
    let product_name: String = String::from("mobile");
    let product_price: u32 = 2_340;
    let product_quantity: u32 = 10_000;

    println!(
        "product {} has {} quantity and price {} dollar",
        product_name, product_quantity, product_price
    );

    // example 2.2 : 1. Create a tuple containing a device name and its numeric ID. Print the tuple with {:?}.
    let device: (String, u32) = (String::from("Tablet"), 1234);
    println!("{:?}", device);

    // example 3.1 : Create variables for a signed integer, an unsigned integer, a floating-point value, a Boolean, and a character. Give each variable an explicit type.
    let singed_num: i32 = 123;
    let unsigned_num: u64 = 123_456;
    let flaot_num: f32 = 45.9;
    let bool_value: bool = true;
    let char_value: char = 'S';

    println!(
        "singed {}, unsigned {}, float {}, bool {}, char {}",
        singed_num, unsigned_num, flaot_num, bool_value, char_value
    );

    // example 3.3 : Create a tuple representing a 2D point and an array containing five sensor readings. Print the second coordinate and the third sensor reading.
    let point: (f32, f32) = (10.5, -21.3);
    let sensors_data: [f64; 5] = [1.0, 2.0, 3.0, 4.0, 5.0];

    println!("y is {} and third sensor is {}", point.1, sensors_data[2]);

    // example 4.1 : Create a type alias named Celsius for f64. Use it for a temperature variable and print the value.
    type Celsius = f64;
    let temperature: Celsius = 24.5;

    println!("temperature is {} celsius", temperature);

    // example 4.2 : Create aliases named UserId (u64) and Voltage (f32). Declare one variable of each alias and print them.
    type UserId = u64;
    type Voltage = f32;
    let device_config: (UserId, Voltage) = (123456789, 3.3);
    println!("id {} has voltage {}.", device_config.0, device_config.1);

    // example 5.1 : Declare an unsigned 8-bit integer with the value 200 and a 64-bit floating-point value with the value 3.14159, using suffixes rather than type annotations.
    let int_8 = 200_u8;
    let pi = 3.14159_f64;
    println!("8 bit integer {} | 64 bit float {}", int_8, pi);

    // example 5.2 : Declare 10_u32 and 5_u32, add them, and print the result. Then try changing one operand to u64 and observe the compiler error.
    let num_1: u32 = 10_u32;
    let num_2: u32 = 5_u32;

    println!("{} + {} = {}", num_1, num_2, num_1 + num_2);

    // example 6.2 : Declare a mutable variable named counter, initialize it to 0, increase it three times, and print its final value.
    let mut counter: i32 = 0;
    print!("first {} ", counter);
    counter += 1;
    print!("second {} ", counter);
    counter += 1;
    println!("second {} ", counter);

    // example 7.1 : Declare a variable outside a block and another variable inside it. Print both inside the block, then print only the outer variable after the block.
    let outer_var: &str = "outer";
    {
        let inner_var: &str = "inner";
        println!("outter : {}, inner : {}", outer_var, inner_var);
    }
    println!("outter : {outer_var}");

    // example 7.2 : Create a block that declares two integers and returns their product as its final expression. Store the block's result in a variable and print it.
    let mut result: i32 = 0;
    print!("initial result is {result} the ");
    {
        let a: i32 = 12;
        let b: i32 = 5;
        result = a * b;
    }
    println!("result changed to {}", result);

    // example 8.1 : Define a constant named MAX_TEMPERATURE with type f64. Use it in a calculation and print the result.
    const MAX_TEMPERATURE: f64 = 25.5;
    println!("10 percent of MAX_TEMPERATURE : {}", MAX_TEMPERATURE * 0.1);

    // example 8.2 : Define constants for the number of wheels and the maximum battery voltage of a robot. Use descriptive names and explicit types.
    const WHEELS: u8 = 4;
    const MAX_BATTERY_VLOTAGE: f64 = 5.0;
    println!(
        "machine with {} wheel have max voltage of {} volt.",
        WHEELS, MAX_BATTERY_VLOTAGE
    );

    // exampole 9.1 : Declare an immutable variable named number with the value 10. Shadow it with a new binding that multiplies the old value by 2. Print the final value.
    let number: i32 = 10;
    print!("initial value of number is {number}");
    let number: i32 = number * 2;
    println!(" fianl value of number is {number}");

    // example 9.2 : Start with a string containing a numeric value, shadow it with a trimmed version, and then shadow it again with the parsed integer. Print the integer.
    let str_number: &str = "  12345     ";
    let str_number: &str = str_number.trim();
    let str_number: i32 = str_number.parse::<i32>().expect("Invalid number");

    println!("integer value of str number {str_number}");

    // example 10.1 : Ask the user to enter their city. Read it with read_line() and print a welcome message.
    println!("enter city : ");
    let mut city: String = String::new();
    let _ = std::io::stdin().read_line(&mut city).expect("error");

    println!("welcome to {}", city);

    // example 10.2 : Ask the user for their favorite programming language, store the input in a mutable String, and print it.
    print!("enter your favorite programming language : ");
    std::io::stdout()
        .flush()
        .expect("can not flush the buffer !");

    let mut fav_language: String = String::new();

    std::io::stdin()
        .read_line(&mut fav_language)
        .expect("can not read the input !");

    println!("favorite language is : {}", fav_language);

    // example 11.1 : Ask the user for two integers, parse them as i32, add them, and print the sum.
    let mut str_input_1: String = String::new();
    let mut str_input_2: String = String::new();

    println!("enter two number : ");

    let _ = std::io::stdin()
        .read_line(&mut str_input_1)
        .expect("can not read the input !");
    let _ = std::io::stdin()
        .read_line(&mut str_input_2)
        .expect("can not read the input !");

    let num_1: i32 = str_input_1
        .trim()
        .parse::<i32>()
        .expect("can not parse the the input as number !");
    let num_2: i32 = str_input_2
        .trim()
        .parse::<i32>()
        .expect("can not parse the the input as number !");

    println!("sum of input 1 and input 2 => {}", num_1 + num_2);

    // example 11.2 : Ask for a distance in meters, parse it as f64, convert it to centimeters, and print the result.
    println!("enter a number as meter : ");

    let mut str_input_3: String = String::new();
    let _ = std::io::stdin()
        .read_line(&mut str_input_3)
        .expect("can not read the input !");

    let num_1: f64 = str_input_3
        .trim()
        .parse::<f64>()
        .expect("can not parse the the input as number !")
        * 100.0;

    println!("centimeters : {}", num_1);

    // example 12.1 : Split "red,green,blue" using the comma and print each color on a separate line.
    let colors: String = String::from("red,green,blue");
    let mut color = colors.split(",");
    println!(
        "color 1 : {}",
        color
            .next()
            .expect("there are nothing to split and iterate")
    );
    println!(
        "color 2 : {}",
        color
            .next()
            .expect("there are nothing to split and iterate")
    );
    println!(
        "color 3 : {}",
        color
            .next()
            .expect("there are nothing to split and iterate")
    );

    // example 12.2 : Split "12, 24, 36", trim each part, parse each as i32, and print the numbers.
    let numbers: String = String::from("12, 24, 36");
    let mut number = numbers.split(',');

    let mut trimmed_number: i32 = number
        .next()
        .expect("there are nothing to split and iterate")
        .trim()
        .parse::<i32>()
        .expect("can not convert to i32");
    println!("number 1 : {}", trimmed_number);

    trimmed_number = number
        .next()
        .expect("there are nothing to split and iterate")
        .trim()
        .parse::<i32>()
        .expect("can not convert to i32");
    println!("number 2 : {}", trimmed_number);

    trimmed_number = number
        .next()
        .expect("there are nothing to split and iterate")
        .trim()
        .parse::<i32>()
        .expect("can not convert to i32");
    println!("number 3 : {}", trimmed_number);

    // example 13.1 : Ask for a user's age and whether they have a ticket. Use >= and && to determine whether they meet both conditions.

    println!("enter your age :");
    let mut age: String = String::new();
    let _ = std::io::stdin()
        .read_line(&mut age)
        .expect("can not read !");

    let age: i32 = age.trim().parse::<i32>().expect("can not parse to i32");
    let has_ticket: bool = true;

    println!("the condition is : {}", (age > 18) && has_ticket);

    // example 13.2 : Create two Boolean variables and print the results of &&, ||, and !. Then create two integers and demonstrate bitwise & and |.
    let t: bool = true;
    let f: bool = false;
    println!("&& ---> {}", t && f);
    println!("|| ---> {}", t || f);
    println!("! true ---> {}", !t);
    println!("101 | 111 ---> {}", 0b101 | 0b111);
    println!("101 & 111 ---> {}", 0b101 & 0b111);
}
