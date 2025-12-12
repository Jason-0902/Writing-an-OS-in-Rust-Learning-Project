// main.rs

#![no_std]

fn main() {}

use core::panic::PanicInfo;

// panic info includes file and line number and chooseably error message
// this function won't return
// panic is divergent function
// diverging functions don't have return value
// only retrurn type is "never" type "!"

#[panic_handler]

fn panic(_info: &PanicInfo) -> ! {
    loop {}
}