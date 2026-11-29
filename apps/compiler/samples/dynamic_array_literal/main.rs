#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
fn method0(mut v0: &Rc<RefCell<Vec<i32>>>, mut v1: i32) -> i32 {
    let v2: i32 = (v0.borrow().len() as i32);
    let v3: i32 = v1.wrapping_add(v2);
    let v4: i32 = v3.wrapping_sub(11757i32);
    v4
}
fn spiral_main() -> i32 {
    let xs_v0: Rc<RefCell<Vec<i32>>> = Rc::new(RefCell::new(vec![3i32, 5i32, 7i32, 11i32]));
    let i_v1: i32 = 3i32;
    let v2: i32 = xs_v0.borrow()[0i32 as usize];
    let v3: i32 = xs_v0.borrow()[1i32 as usize];
    let v4: i32 = 10i32.wrapping_mul(v3);
    let v5: i32 = v2.wrapping_add(v4);
    let v6: i32 = xs_v0.borrow()[2i32 as usize];
    let v7: i32 = 100i32.wrapping_mul(v6);
    let v8: i32 = v5.wrapping_add(v7);
    let v9: i32 = xs_v0.borrow()[i_v1 as usize];
    let v10: i32 = 1000i32.wrapping_mul(v9);
    let weighted_v11: i32 = v8.wrapping_add(v10);
    method0(&xs_v0, weighted_v11)
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
