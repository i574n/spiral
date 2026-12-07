#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
#[derive(Clone)]
enum US0 {
    US0_Empty,
    US0_Nested(Rc<RefCell<Vec<Rc<Vec<std::cell::Cell<i32>>>>>>),
}
fn bump_0(mut v0: US0) -> i32 {
    match v0 {
        US0::US0_Empty => {
            0i32
        }
        US0::US0_Nested(outer) => {
            let mut outer: Rc<RefCell<Vec<Rc<Vec<std::cell::Cell<i32>>>>>> = outer;
            let mut inner: Rc<Vec<std::cell::Cell<i32>>> = outer.borrow()[0i32 as usize].clone();
            let mut value: i32 = inner[0i32 as usize].get();
            let v4: i32 = value.wrapping_add(1i32);
            inner[0i32 as usize].set(v4);
            0i32
        }
    }
}
fn score_1(mut v0: US0) -> i32 {
    match v0 {
        US0::US0_Empty => {
            0i32
        }
        US0::US0_Nested(outer) => {
            let mut outer: Rc<RefCell<Vec<Rc<Vec<std::cell::Cell<i32>>>>>> = outer;
            let mut a: Rc<Vec<std::cell::Cell<i32>>> = outer.borrow()[0i32 as usize].clone();
            let mut b: Rc<Vec<std::cell::Cell<i32>>> = outer.borrow()[1i32 as usize].clone();
            let v4: i32 = a[0i32 as usize].get();
            let v5: i32 = a[1i32 as usize].get();
            let v6: i32 = v4.wrapping_add(v5);
            let v7: i32 = b[0i32 as usize].get();
            let v8: i32 = v6.wrapping_add(v7);
            let v9: i32 = b[1i32 as usize].get();
            let v10: i32 = v8.wrapping_add(v9);
            v10
        }
    }
}
fn spiral_main() -> i32 {
    let mut n: i32 = 2i32;
    let mut outer: Rc<RefCell<Vec<Rc<Vec<std::cell::Cell<i32>>>>>> = Rc::new(RefCell::new(vec![<Rc<Vec<std::cell::Cell<i32>>>>::default(); n as usize]));
    let mut left: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); n as usize]);
    let mut right: Rc<Vec<std::cell::Cell<i32>>> = Rc::new(vec![std::cell::Cell::new(<i32>::default()); n as usize]);
    left[0i32 as usize].set(3i32);
    left[1i32 as usize].set(4i32);
    right[0i32 as usize].set(5i32);
    right[1i32 as usize].set(6i32);
    outer.borrow_mut()[0i32 as usize] = left;
    outer.borrow_mut()[1i32 as usize] = right;
    let x_v4: US0 = US0::US0_Nested(outer.clone());
    let mut bump_result: i32 = bump_0(x_v4);
    let x_v6: US0 = US0::US0_Nested(outer);
    let v7: i32 = score_1(x_v6);
    let v8: i32 = v7.wrapping_add(bump_result);
    let v9: i32 = v8.wrapping_sub(19i32);
    v9
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
