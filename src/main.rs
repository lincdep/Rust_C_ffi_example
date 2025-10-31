use std::ffi::{self};
use std::ffi::{CString, c_int};

unsafe extern "C" {
    fn add_numbers(a: ffi::c_int, b: ffi::c_int) -> c_int;
    fn handle_data(ptr: *const ffi::c_void);
    fn create_buffer() -> *const ffi::c_void;
    fn free_memory(ptr: *const ffi::c_void);
    fn get_ascii_string() -> *const ffi::c_char; // a c string is a ptr to an array
    // of bytes
    fn print_rust_msg(msg: *const ffi::c_char);
    fn print_order(ptr: *const Order);
}

#[repr(C)]
struct Order {
    name: *const ffi::c_char,
    price: f32,
    quantity: u32,
}

fn main() {
    println!("Hello, world!");
    let num: i32 = 100;
    let num_ptr = (&num as *const i32) as *const ffi::c_void;
    let sum: i32 = unsafe { add_numbers(2, 3) };
    println!("sum is {sum}");

    unsafe {
        handle_data(num_ptr);
        let c_buff = create_buffer();
        let c_val = c_buff as *const i32;
        println!("From Rust: val in c buff = {}", *c_val);
        free_memory(c_buff);

        let c_char_ptr = get_ascii_string();
        let c_str = ffi::CStr::from_ptr(c_char_ptr);
        match c_str.to_str() {
            Ok(str) => println!("valid utf8 str from C: {str}"),
            Err(_) => println!("did not get a valid utf8 from c's get_ascii_string()"),
        }
    }
    let rust_str_msg: &str = "Hello from rust str";
    match CString::new(rust_str_msg) {
        Ok(rust_msg_as_c_string) => unsafe {
            print_rust_msg(rust_msg_as_c_string.as_ptr());
        },
        Err(_) => println!("could not create a valid C string from a rust string"),
    }

    // Struct
    let name = ffi::CString::new("Pumkin").expect("could not convert to Cstring");
    let order = Order {
        name: name.as_ptr(),
        price: 13.95,
        quantity: 2,
    };

    unsafe {
        print_order(&order); // *const Order 
    }
}
