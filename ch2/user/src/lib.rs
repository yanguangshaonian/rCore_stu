#![no_std]
#![feature(linkage)]  // 开启弱链接特性

#[linkage = "weak"]  // 设置我们默认的main函数, 弱链接
#[no_mangle]
fn main() -> i32 {
    panic!("Cannot find main!");
}