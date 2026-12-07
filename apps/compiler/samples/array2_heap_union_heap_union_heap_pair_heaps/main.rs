#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
struct Heap0 { l0: i32, l1: Rc<str> }
struct Heap1 { l0: Rc<Heap0>, l1: Rc<Heap0> }
struct Heap2 { l0: Rc<Heap1>, l1: i32 }
#[derive(Clone)]
enum US0 {
    US0_None,
    US0_Held(Rc<Heap2>),
}
struct Heap3 { l0: US0 }
#[derive(Clone)]
enum US1 {
    US1_Absent,
    US1_Box(Rc<Heap3>),
}
struct Heap4 { l0: US1 }
impl Default for US1 {
    fn default() -> Self {
        US1::US1_Absent
    }
}
impl Default for Heap4 {
    fn default() -> Self {
        Heap4 { l0: <US1>::default() }
    }
}
fn score_0(mut v0: US1) -> i32 {
    match v0 {
        US1::US1_Absent => {
            1i32
        }
        US1::US1_Box(box_v1) => {
            let box_v1: Rc<Heap3> = box_v1;
            let mut opened: US0 = box_v1.l0.clone();
            match opened {
                US0::US0_Held(inner) => {
                    let mut inner: Rc<Heap2> = inner;
                    let (mut inner_opened_v4, mut inner_opened_v5): (Rc<Heap1>, i32) = (inner.l0.clone(), inner.l1);
                    let (mut deep_opened_v6, mut deep_opened_v7): (Rc<Heap0>, Rc<Heap0>) = (inner_opened_v4.l0.clone(), inner_opened_v4.l1.clone());
                    let (mut left_opened_v8, mut left_opened_v9): (i32, Rc<str>) = (deep_opened_v6.l0, deep_opened_v6.l1.clone());
                    let (mut right_opened_v10, mut right_opened_v11): (i32, Rc<str>) = (deep_opened_v7.l0, deep_opened_v7.l1.clone());
                    let v12: bool = left_opened_v8 == 7i32;
                    let v14: bool = if v12 {
                        let v13: bool = &*left_opened_v9 == "hi";
                        v13
                    } else {
                        false
                    };
                    let v16: bool = if v14 {
                        let v15: bool = right_opened_v10 == 4i32;
                        v15
                    } else {
                        false
                    };
                    let v18: bool = if v16 {
                        let v17: bool = &*right_opened_v11 == "yo";
                        v17
                    } else {
                        false
                    };
                    let v20: bool = if v18 {
                        let v19: bool = inner_opened_v5 == 2i32;
                        v19
                    } else {
                        false
                    };
                    if v20 {
                        0i32
                    } else {
                        1i32
                    }
                }
                US0::US0_None => {
                    1i32
                }
            }
        }
    }
}
fn score_b_1(mut v0: US1) -> i32 {
    match v0 {
        US1::US1_Absent => {
            1i32
        }
        US1::US1_Box(box_v1) => {
            let box_v1: Rc<Heap3> = box_v1;
            let mut opened: US0 = box_v1.l0.clone();
            match opened {
                US0::US0_Held(inner) => {
                    let mut inner: Rc<Heap2> = inner;
                    let (mut inner_opened_v4, mut inner_opened_v5): (Rc<Heap1>, i32) = (inner.l0.clone(), inner.l1);
                    let (mut deep_opened_v6, mut deep_opened_v7): (Rc<Heap0>, Rc<Heap0>) = (inner_opened_v4.l0.clone(), inner_opened_v4.l1.clone());
                    let (mut left_opened_v8, mut left_opened_v9): (i32, Rc<str>) = (deep_opened_v6.l0, deep_opened_v6.l1.clone());
                    let (mut right_opened_v10, mut right_opened_v11): (i32, Rc<str>) = (deep_opened_v7.l0, deep_opened_v7.l1.clone());
                    let v12: bool = left_opened_v8 == 8i32;
                    let v14: bool = if v12 {
                        let v13: bool = &*left_opened_v9 == "ok";
                        v13
                    } else {
                        false
                    };
                    let v16: bool = if v14 {
                        let v15: bool = right_opened_v10 == 5i32;
                        v15
                    } else {
                        false
                    };
                    let v18: bool = if v16 {
                        let v17: bool = &*right_opened_v11 == "no";
                        v17
                    } else {
                        false
                    };
                    let v20: bool = if v18 {
                        let v19: bool = inner_opened_v5 == 9i32;
                        v19
                    } else {
                        false
                    };
                    if v20 {
                        0i32
                    } else {
                        1i32
                    }
                }
                US0::US0_None => {
                    1i32
                }
            }
        }
    }
}
fn spiral_main() -> i32 {
    let mut a0: i32 = 7i32;
    let mut b0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("hi"); } LIT.with(|lit| lit.clone()) };
    let mut left_heap: Rc<Heap0> = Rc::new(Heap0 { l0: a0, l1: b0 });
    let mut c0: i32 = 4i32;
    let mut d0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("yo"); } LIT.with(|lit| lit.clone()) };
    let mut right_heap: Rc<Heap0> = Rc::new(Heap0 { l0: c0, l1: d0 });
    let mut inner: Rc<Heap1> = Rc::new(Heap1 { l0: left_heap, l1: right_heap });
    let mut e0: i32 = 2i32;
    let mut outer: Rc<Heap2> = Rc::new(Heap2 { l0: inner, l1: e0 });
    let v9: US0 = US0::US0_Held(outer);
    let box_v10: Rc<Heap3> = Rc::new(Heap3 { l0: v9 });
    let v11: US1 = US1::US1_Box(box_v10);
    let mut first: Rc<Heap4> = Rc::new(Heap4 { l0: v11 });
    let mut a1: i32 = 8i32;
    let mut b1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("ok"); } LIT.with(|lit| lit.clone()) };
    let mut left_heap_b: Rc<Heap0> = Rc::new(Heap0 { l0: a1, l1: b1 });
    let mut c1: i32 = 5i32;
    let mut d1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("no"); } LIT.with(|lit| lit.clone()) };
    let mut right_heap_b: Rc<Heap0> = Rc::new(Heap0 { l0: c1, l1: d1 });
    let mut inner_b: Rc<Heap1> = Rc::new(Heap1 { l0: left_heap_b, l1: right_heap_b });
    let mut e1: i32 = 9i32;
    let mut outer_b: Rc<Heap2> = Rc::new(Heap2 { l0: inner_b, l1: e1 });
    let v22: US0 = US0::US0_Held(outer_b);
    let mut box_b: Rc<Heap3> = Rc::new(Heap3 { l0: v22 });
    let v24: US1 = US1::US1_Box(box_b);
    let mut second: Rc<Heap4> = Rc::new(Heap4 { l0: v24 });
    let mut values: Rc<RefCell<Vec<Rc<Heap4>>>> = Rc::new(RefCell::new(vec![<Rc<Heap4>>::default(); 2i32 as usize]));
    values.borrow_mut()[0i32 as usize] = first;
    values.borrow_mut()[1i32 as usize] = second;
    let mut loaded0: Rc<Heap4> = values.borrow()[0i32 as usize].clone();
    let mut loaded1: Rc<Heap4> = values.borrow()[1i32 as usize].clone();
    let mut opened0: US1 = loaded0.l0.clone();
    let mut opened1: US1 = loaded1.l0.clone();
    let mut s0: i32 = score_0(opened0);
    let mut s1: i32 = score_b_1(opened1);
    let v33: bool = s0 == 0i32;
    let v35: bool = if v33 {
        let v34: bool = s1 == 0i32;
        v34
    } else {
        false
    };
    if v35 {
        0i32
    } else {
        1i32
    }
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
