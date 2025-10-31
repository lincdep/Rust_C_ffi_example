use core::ffi;
use std::ffi::c_int;

unsafe extern "C" {
    fn add_numbers(a: ffi::c_int, b: ffi::c_int) -> c_int;
}

fn main() {
    println!("Hello, world!");
    let sum: i32 = unsafe { add_numbers(2, 3) };
    println!("sum is {sum}");
}
