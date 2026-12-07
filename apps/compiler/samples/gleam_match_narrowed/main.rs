#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
#[derive(Clone)]
enum US0 {
    US0_Circle(i32),
    US0_Square(i32),
    US0_Tri(i32),
    US0_Dot,
}
fn pick_0(mut v0: i32) -> US0 {
    let v1: bool = v0 == 0i32;
    if v1 {
        US0::US0_Circle(5i32)
    } else {
        let v3: bool = v0 == 1i32;
        if v3 {
            US0::US0_Square(4i32)
        } else {
            let v5: bool = v0 == 2i32;
            if v5 {
                US0::US0_Tri(7i32)
            } else {
                US0::US0_Dot
            }
        }
    }
}
fn measure_1(mut v0: US0, mut v1: i32) -> i32 {
    match &v0 {
        US0::US0_Circle(r) => {
            let mut r: i32 = *r;
            let v3: i32 = r.wrapping_mul(3i32);
            v3
        }
        _ => {
            let mut bonus: i32 = v1.wrapping_mul(v1);
            let mut flag: bool = bonus > 3i32;
            match v0 {
                US0::US0_Dot => {
                    bonus
                }
                US0::US0_Square(a) => {
                    let mut a: i32 = a;
                    if flag {
                        let v7: i32 = a.wrapping_mul(a);
                        v7
                    } else {
                        a
                    }
                }
                US0::US0_Tri(b) => {
                    let mut b: i32 = b;
                    if flag {
                        let v10: i32 = b.wrapping_mul(2i32);
                        v10
                    } else {
                        b
                    }
                }
                _ => unreachable!(),
            }
        }
    }
}
fn measure_tri_2(mut v0: US0, mut v1: i32) -> i32 {
    match &v0 {
        US0::US0_Circle(r) => {
            let mut r: i32 = *r;
            r
        }
        US0::US0_Dot => {
            0i32
        }
        US0::US0_Square(a) => {
            let mut a: i32 = *a;
            a
        }
        _ => {
            let mut shift: i32 = v1.wrapping_add(2i32);
            match v0 {
                US0::US0_Tri(b) => {
                    let mut b: i32 = b;
                    let v6: i32 = b.wrapping_mul(shift);
                    v6
                }
                _ => unreachable!(),
            }
        }
    }
}
fn spiral_main() -> i32 {
    let mut a: i32 = 0i32;
    let s_v1: US0 = pick_0(a);
    let v2: i32 = measure_1(s_v1, a);
    let k_v3: i32 = a.wrapping_add(1i32);
    let s_v4: US0 = pick_0(k_v3);
    let v5: i32 = measure_1(s_v4, k_v3);
    let v6: i32 = v2.wrapping_add(v5);
    let k_v7: i32 = a.wrapping_add(2i32);
    let s_v8: US0 = pick_0(k_v7);
    let v9: i32 = measure_1(s_v8, k_v7);
    let v10: i32 = v6.wrapping_add(v9);
    let k_v11: i32 = a.wrapping_add(3i32);
    let s_v12: US0 = pick_0(k_v11);
    let v13: i32 = measure_1(s_v12, k_v11);
    let mut narrowed: i32 = v10.wrapping_add(v13);
    let s_v15: US0 = pick_0(k_v7);
    let v16: i32 = measure_tri_2(s_v15, a);
    let v17: i32 = narrowed.wrapping_add(v16);
    let s_v18: US0 = pick_0(a);
    let v19: i32 = measure_tri_2(s_v18, a);
    let v20: i32 = v17.wrapping_add(v19);
    v20
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
