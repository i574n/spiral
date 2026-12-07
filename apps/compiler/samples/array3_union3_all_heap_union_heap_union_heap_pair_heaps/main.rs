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
    US1_Mark(i32),
}
impl Default for US1 {
    fn default() -> Self {
        US1::US1_Absent
    }
}
fn score_0(mut v0: US1) -> i32 {
    match v0 {
        US1::US1_Absent => {
            1i32
        }
        US1::US1_Box(box_v3) => {
            let box_v3: Rc<Heap3> = box_v3;
            let mut opened: US0 = box_v3.l0.clone();
            match opened {
                US0::US0_Held(inner) => {
                    let mut inner: Rc<Heap2> = inner;
                    let (mut inner_opened_v6, mut inner_opened_v7): (Rc<Heap1>, i32) = (inner.l0.clone(), inner.l1);
                    let (mut deep_opened_v8, mut deep_opened_v9): (Rc<Heap0>, Rc<Heap0>) = (inner_opened_v6.l0.clone(), inner_opened_v6.l1.clone());
                    let (mut left_opened_v10, mut left_opened_v11): (i32, Rc<str>) = (deep_opened_v8.l0, deep_opened_v8.l1.clone());
                    let (mut right_opened_v12, mut right_opened_v13): (i32, Rc<str>) = (deep_opened_v9.l0, deep_opened_v9.l1.clone());
                    let v14: bool = left_opened_v10 == 7i32;
                    let v16: bool = if v14 {
                        let v15: bool = &*left_opened_v11 == "hi";
                        v15
                    } else {
                        false
                    };
                    let v18: bool = if v16 {
                        let v17: bool = right_opened_v12 == 4i32;
                        v17
                    } else {
                        false
                    };
                    let v20: bool = if v18 {
                        let v19: bool = &*right_opened_v13 == "yo";
                        v19
                    } else {
                        false
                    };
                    let v22: bool = if v20 {
                        let v21: bool = inner_opened_v7 == 2i32;
                        v21
                    } else {
                        false
                    };
                    if v22 {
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
        US1::US1_Mark(_) => {
            1i32
        }
    }
}
fn spiral_main() -> i32 {
    let mut n: i32 = 7i32;
    let mut word: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("hi"); } LIT.with(|lit| lit.clone()) };
    let mut left_heap: Rc<Heap0> = Rc::new(Heap0 { l0: n, l1: word });
    let mut m: i32 = 4i32;
    let mut other: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("yo"); } LIT.with(|lit| lit.clone()) };
    let mut right_heap: Rc<Heap0> = Rc::new(Heap0 { l0: m, l1: other });
    let mut inner: Rc<Heap1> = Rc::new(Heap1 { l0: left_heap, l1: right_heap });
    let mut mark: i32 = 2i32;
    let mut outer: Rc<Heap2> = Rc::new(Heap2 { l0: inner, l1: mark });
    let mut on: bool = true;
    let mut held: US0 = if on {
        US0::US0_Held(outer)
    } else {
        US0::US0_None
    };
    let box_v13: Rc<Heap3> = Rc::new(Heap3 { l0: held });
    let mut use_box: bool = true;
    let mut wrapped: US1 = if use_box {
        US1::US1_Box(box_v13)
    } else {
        US1::US1_Mark(1i32)
    };
    let mut tag: i32 = 3i32;
    let mut values: Rc<RefCell<Vec<US1>>> = Rc::new(RefCell::new(vec![<US1>::default(); 3i32 as usize]));
    values.borrow_mut()[0i32 as usize] = wrapped;
    let v20: US1 = US1::US1_Mark(tag);
    values.borrow_mut()[1i32 as usize] = v20;
    let v21: US1 = US1::US1_Absent;
    values.borrow_mut()[2i32 as usize] = v21;
    let x_v22: US1 = values.borrow()[0i32 as usize].clone();
    let mut box_score: i32 = score_0(x_v22);
    let x_v24: US1 = values.borrow()[1i32 as usize].clone();
    let mut mark_score: i32 = score_0(x_v24);
    let x_v26: US1 = values.borrow()[2i32 as usize].clone();
    let mut absent_score: i32 = score_0(x_v26);
    let v28: bool = box_score == 0i32;
    let v30: bool = if v28 {
        let v29: bool = mark_score == 1i32;
        v29
    } else {
        false
    };
    let v32: bool = if v30 {
        let v31: bool = absent_score == 1i32;
        v31
    } else {
        false
    };
    if v32 {
        0i32
    } else {
        1i32
    }
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
