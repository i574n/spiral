#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)]
use std::cell::RefCell;
use std::rc::Rc;
fn lcg_0(mut v0: u64, mut v1: u64, mut v2: i32, mut v3: u64) -> u64 {
    loop {
        let v4: bool = v2 == 0i32;
        if v4 {
            return v3;
        } else {
            let mut n: i32 = v2.wrapping_sub(1i32);
            let v6: u64 = v3.wrapping_mul(v0);
            let mut s: u64 = v6.wrapping_add(v1);
            (v2, v3) = (n, s);
            continue;
        }
    }
}
fn spiral_main() -> i32 {
    let mut seed0: u64 = 42u64;
    let mut multiplier: u64 = 6364136223846793005u64;
    let mut increment: u64 = 1442695040888963407u64;
    let mut steps: i32 = 1000i32;
    let mut seed: u64 = lcg_0(multiplier, increment, steps, seed0);
    print!("lcg {}\n", seed);
    let mut big: i64 = 9223372036854775807i64;
    let mut small: i64 = -9223372036854775807i64;
    let mut top: u64 = 18446744073709551615u64;
    let v8: i64 = small.wrapping_sub(1i64);
    let v9: u64 = top.wrapping_add(2u64);
    print!("max {} min {} wrap {}\n", big, v8, v9);
    let mut a: i64 = -9007199254740993i64;
    let mut b: i64 = 7i64;
    let v12: i64 = a.wrapping_div(b);
    let v13: i64 = a.wrapping_rem(b);
    print!("div {} mod {}\n", v12, v13);
    let v14: i64 = a.wrapping_shr((3i32) as u32);
    let v15: u64 = seed.wrapping_shr((60i32) as u32);
    print!("shl {} shr {} ushr {}\n", 4611686018427387904i64, v14, v15);
    let v16: u64 = seed & 18446744069414584320u64;
    let v17: i64 = a | 255i64;
    let v18: u64 = seed ^ multiplier;
    print!("and {} or {} xor {}\n", v16, v17, v18);
    let mut f: f64 = 1E+18f64;
    let mut g: i64 = (f as i64);
    let mut h: u32 = (seed as u32);
    let mut k: f64 = (a as f64);
    let v23: bool = k < 0.0f64;
    let mut negative: i32 = if v23 {
        1i32
    } else {
        0i32
    };
    print!("conv {} {} {}\n", g, h, negative);
    let v25: bool = seed > multiplier;
    if v25 {
        1i32
    } else {
        0i32
    }
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
