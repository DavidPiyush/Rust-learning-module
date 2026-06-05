// fn main() {
    //println!("David Piyush");
    //print!("Hello, world!"); // This line will print without a newline at the end
    // The next line will print with a newline at the end
    //println!("This is a test of the print macro.");

    // DATA TYPES 
    // 1) Integers
    /*
    let mut num:u8 = 120;
    println!("The value of num is : {}", num);
    num = 100;
    println!("The value of num is : {}", num);
   */

  // &str
// let string_literal:&str = "Hi, I am David Piyush";
// println!("{}", string_literal);

// String
// let mut string_object:String =String::from("Hello, I am David Piyush");
// string_object.push_str(" and I am a Rustacean!");
// println!("{}", string_object);

/* 
let emp_info:(&str,u8) = ("DAVID PIYUSH", 25);

let emp_name = emp_info.0;
let emp_age = emp_info.1;

 destructuring tuple
let (name, age) = emp_info;
println!("Employee Name: {}, Employee Age: {}", name, age);


let num1:u8 = 10;
let num2:u8=20;
// print_value(7)
let result:u8 = add(num1,num2);
println!("The result of adding {} and {} is: {}", num1, num2, result);
*/

// }

// fn print_value(item:u8){
//   println!("{}",item);
// }

// fn add(a:u8,b:u8)->u8{
//   return a + b;
// }

// ownership :-
// Rule 1: Each value in Rust has a variable that is its "owner".
// Rule 2: A value can only have one owner at a time.
// Rule 3: When the owner of a value goes out of scope, Rust will automatically clean up the value.

// fn main(){
// let str1 = String::from("Hello, Rustacean!");
// let str2= str1;

//println!("str1: {}", str1); // This will cause a compile-time error because str1 is no longer valid
// println!("str2: {}", str2); // This is valid because str2 is the new owner of the string

// let x:String = String::from("Hello, Rustacean!");
// process_value(x);
// println!("Value of x after function call: {}", x); 

// let s1:String = get_string(); // moved owner
// println!("This is s1: {}",s1); 

// let s2:String =String::from("World"); // first owner
// let s3:String = send_get_string(s2); // s2 as moved owner

// println!("This is s3: {}",s3);

// let s1:String = String::from("Hello");
// let (s2,len) = calculate_length(s1);

// println!("The length of '{}' is {}", s2,len);
// }


// fn calculate_length(s:String)->(String,usize){
//   let length = s.len(); 

//   return (s, length); 
// }
// fn get_string()->String{
//   let new_string:String = String::from("Hello, Rustacean!"); // owner of new_string
//   return new_string;
// }

// fn send_get_string(s:String)->String{
//   return s; // s is moved owner
// }

// 1) Hello 
// 2) error

// fn process_value(value:String){
//   println!("processing value: {}",value);
// }

/*
let x:u8 = 5;
process_value(x);
println!("Value of x after function call: {}", x); 
 */


// borrow operation
//  fn main(){
// let s1:String = String::from("Hello");
// let len:usize = calculate_length(&s1);
// println!("The Length of {} is {}",s1,len);
//  }

//  fn calculate_length(s2:&String)->usize{
//   return  s2.len()
//  }

// fn main(){
//   let mut s1:String = String::from("Hello");
//   let w1 = &mut s1;
//   w1.push_str(" World");
//   println!("w1={}",w1);
  
//   let w2 = &mut s1;
//   w2.push_str(" code");
//   // println!("w1={}",w1);
//   println!("w2={}",w2);

//   // println!("w1={} w2={}",w1,w2);
// }

// Refernce

// fn main(){
//   let mut x =5;
//   // println!("x={:p}",&x);
//   x=x+1; // 6
 

//   let y = &mut x;
//   *y=*y+1; // 7
//   println!("y={}",y); // auto dereferencing
// }

// fn main(){
//   let reference_to_nothing = create_string_ref();
// }

// fn create_string_ref()-> &String{
//   let s:String = String::from("hello");

//   return &s;
// }

fn main(){
  // let float_number =32.3;
  // let float_num2:f32 =0.34;
  // let is_sunny = false;
  // let is_raining:bool = true;
  // let need_umberlla = is_raining && !is_sunny;
  // let letter_a = 'a';

  // let arr1:[u8;5]  = [2,32,23,23,4];

  
}