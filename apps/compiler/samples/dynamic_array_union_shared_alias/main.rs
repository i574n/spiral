#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
#[derive(Clone)]
enum US0 {
    US0_Empty,
    US0_Values(Rc<Vec<std::cell::Cell<i32>>>),
}
fn bump_0(mut v0: US0) -> i32 {
    match v0 {
        US0::US0_Empty => {
            0i32
        }
        US0::US0_Values(values) => {
            let mut values: Rc<Vec<std::cell::Cell<i32>>> = values;
            let v2: i32 = values[0i32 as usize].get();
            let v3: i32 = v2.wrapping_add(1i32);
            values[0i32 as usize].set(v3);
            0i32
        }
    }
}
fn score_1(mut v0: US0) -> i32 {
    match v0 {
        US0::US0_Empty => {
            0i32
        }
        US0::US0_Values(values) => {
            let mut values: Rc<Vec<std::cell::Cell<i32>>> = values;
            let v2: i32 = (values.len() as i32);
            let v3: i32 = values[0i32 as usize].get();
            let v4: i32 = v2.wrapping_add(v3);
            let v5: i32 = values[1i32 as usize].get();
            let v6: i32 = v4.wrapping_add(v5);
            v6
        }
    }
}
fn spiral_main() -> i32 {
    let mut n: i32 = 2i32;
    let mut values: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); n as usize]);
    values[0i32 as usize].set(4i32);
    values[1i32 as usize].set(5i32);
    let x_v2: US0 = US0::US0_Values(values.clone());
    let mut bumped: i32 = bump_0(x_v2);
    let x_v4: US0 = US0::US0_Values(values);
    let v5: i32 = score_1(x_v4);
    let v6: i32 = v5.wrapping_add(bumped);
    let v7: i32 = v6.wrapping_sub(12i32);
    v7
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
