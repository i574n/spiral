#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
fn spiral_main() -> i32 {
    let mut a: i32 = 43i32;
    let mut b: i32 = 15i32;
    let mut shift: i32 = 2i32;
    let mut left_shift: i32 = 5i32;
    let mut and_value: i32 = a & b;
    let mut or_value: i32 = a | b;
    let mut xor_value: i32 = a ^ b;
    let mut complement_value: i32 = !a;
    let mut complement_byte: i32 = complement_value & 255i32;
    let mut left_value: i32 = 1i32.wrapping_shl((left_shift) as u32);
    let mut right_value: i32 = 168i32.wrapping_shr((shift) as u32);
    let v11: i32 = and_value.wrapping_sub(11i32);
    let v12: i32 = right_value.wrapping_add(v11);
    let v13: i32 = or_value.wrapping_sub(47i32);
    let v14: i32 = v12.wrapping_add(v13);
    let v15: i32 = xor_value.wrapping_sub(36i32);
    let v16: i32 = v14.wrapping_add(v15);
    let v17: i32 = complement_byte.wrapping_sub(212i32);
    let v18: i32 = v16.wrapping_add(v17);
    let v19: i32 = left_value.wrapping_sub(32i32);
    let v20: i32 = v18.wrapping_add(v19);
    v20
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
