#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)] #![recursion_limit = "256"]
use std::cell::RefCell;
use std::rc::Rc;
trait SpiralArray<T> { fn sa_len(&self) -> usize; fn sa_get(&self, i: usize) -> T; fn sa_set(&self, i: usize, v: T); fn sa_to_vec(&self) -> Vec<T>; fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R; fn sa_from_vec(v: Vec<T>) -> Self; }
impl<T: Clone> SpiralArray<T> for Rc<RefCell<Vec<T>>> { fn sa_len(&self) -> usize { self.borrow().len() } fn sa_get(&self, i: usize) -> T { self.borrow()[i].clone() } fn sa_set(&self, i: usize, v: T) { self.borrow_mut()[i] = v; } fn sa_to_vec(&self) -> Vec<T> { self.borrow().clone() } fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R { f(&self.borrow()) } fn sa_from_vec(v: Vec<T>) -> Self { Rc::new(RefCell::new(v)) } }
impl<T: Copy> SpiralArray<T> for Rc<Vec<std::cell::Cell<T>>> { fn sa_len(&self) -> usize { self.len() } fn sa_get(&self, i: usize) -> T { self[i].get() } fn sa_set(&self, i: usize, v: T) { self[i].set(v) } fn sa_to_vec(&self) -> Vec<T> { self.iter().map(std::cell::Cell::get).collect() } fn sa_with_slice<R>(&self, f: impl FnOnce(&[T]) -> R) -> R { let copy: Vec<T> = self.iter().map(std::cell::Cell::get).collect(); f(&copy) } fn sa_from_vec(v: Vec<T>) -> Self { Rc::new(v.into_iter().map(std::cell::Cell::new).collect()) } }
pub fn cells_budget_root() -> std::rc::Rc<str> {
    let marker = std::path::Path::new("apps").join("cells").join("budget").join("cell_budget_cli.spi");
    let from = |start: std::path::PathBuf| {
        start.ancestors().find(|a| a.join(&marker).is_file()).map(|a| a.to_string_lossy().replace('\\', "/"))
    };
    let exe = std::env::current_exe().ok().and_then(from);
    exe.or_else(|| std::env::current_dir().ok().and_then(from)).unwrap_or_default().into()
}
pub fn cells_budget_walk(root: &str) -> std::rc::Rc<str> {
    fn walk(p: &std::path::Path, top: bool, out: &mut Vec<String>) {
        let meta = if top { std::fs::metadata(p) } else { std::fs::symlink_metadata(p) };
        let Ok(meta) = meta else { return };
        if meta.is_dir() {
            let skip = ["target", "node_modules", "deps", "bin", "obj", "_build", ".git", ".history"];
            let skipped = p.file_name().map(|n| skip.contains(&n.to_string_lossy().as_ref())).unwrap_or(false);
            if !top && skipped { return }
            let listed = std::fs::read_dir(p).map(|es| es.flatten().map(|e| e.path()).collect());
            let mut entries: Vec<std::path::PathBuf> = listed.unwrap_or_default();
            entries.sort();
            for path in entries { walk(&path, false, out) }
        } else if meta.is_file()
            && (top || p.extension().map(|x| x == "spi" || x == "spir" || x == "livemd").unwrap_or(false))
        {
            out.push(p.to_string_lossy().replace('\\', "/"))
        }
    }
    let mut out = Vec::new();
    walk(std::path::Path::new(root), true, &mut out);
    out.sort();
    out.dedup();
    out.join("\n").into()
}
pub fn cells_budget_imports(file: &str, source: &str) -> std::rc::Rc<str> {
    let beside_exe = || {
        let exe = std::env::current_exe().ok();
        exe.and_then(|e| e.ancestors().nth(6).map(|p| p.join("lib").join("spiral"))).unwrap_or_default()
    };
    let lib = std::env::var("SPIRAL_LIB").map(std::path::PathBuf::from).unwrap_or_else(|_| beside_exe());
    let dir = std::path::Path::new(file).parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let mut out = Vec::new();
    for line in source.lines() {
        let Some(rest) = line.strip_prefix(":<") else { continue };
        let name_start = rest.trim_start();
        if name_start.len() == rest.len() { continue }
        let named = |c: &char| c.is_ascii_alphanumeric() || *c == '_' || *c == '\'';
        let name: String = name_start.chars().take_while(named).collect();
        if !name.chars().next().map(|c| c.is_ascii_lowercase() || c == '_').unwrap_or(false) { continue }
        for candidate in [dir.join(format!("{name}.spi")), lib.join(format!("{name}.spi"))] {
            if candidate.is_file() { out.push(candidate.to_string_lossy().replace('\\', "/")) }
        }
    }
    out.join("\n").into()
}
fn string_concat(parts: &[&str]) -> Rc<str> {
    let mut joined = Rc::<[u8]>::new_uninit_slice(parts.iter().map(|part| part.len()).sum());
    let bytes = Rc::get_mut(&mut joined).unwrap().as_mut_ptr() as *mut u8;
    let mut at = 0;
    for part in parts {
        unsafe { std::ptr::copy_nonoverlapping(part.as_ptr(), bytes.add(at), part.len()) };
        at += part.len();
    }
    unsafe { Rc::from_raw(Rc::into_raw(joined.assume_init()) as *const str) }
}
fn string_slice(value: &str, from: i64, to: i64) -> Rc<str> {
    let bytes = value.as_bytes();
    let length = bytes.len() as i64;
    if from < 0 || from > length || to < from - 1 || to >= length { std::process::abort(); }
    if to < from { return { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) }; }
    if (bytes[from as usize] & 0xC0) == 0x80 || (to + 1 < length && (bytes[(to + 1) as usize] & 0xC0) == 0x80) { std::process::exit(3); }
    let slice = &bytes[from as usize..(to + 1) as usize];
    match std::str::from_utf8(slice) { Ok(text) => Rc::<str>::from(text), Err(error) => Rc::<str>::from(std::str::from_utf8(&slice[..error.valid_up_to()]).unwrap_or("")) }
}
#[derive(Clone)]
enum UH0 {
    UH0_Nil,
    UH0_Cons(Rc<str>, Rc<UH0>),
}
#[derive(Clone)]
enum US0 {
    US0_Some(Rc<str>),
    US0_None,
}
#[derive(Clone)]
enum UH1 {
    UH1_Nil,
    UH1_Cons(Rc<str>, Rc<str>, Rc<UH1>),
}
#[derive(Clone)]
enum US1 {
    US1_Ok(std::path::PathBuf),
    US1_Error(Rc<str>),
}
#[derive(Clone)]
enum US2 {
    US2_Some(std::path::PathBuf),
    US2_None,
}
#[derive(Clone)]
enum US3 {
    US3_Some(i32),
    US3_None,
}
pub struct Mut0 { pub l0: i32, pub l1: Rc<UH0> }
#[derive(Clone)]
enum UH2 {
    UH2_Nil,
    UH2_Cons(Rc<str>, Rc<str>, Rc<UH2>),
}
#[derive(Clone)]
enum UH3 {
    UH3_Nil,
    UH3_Cons(i32, Rc<UH3>),
}
#[derive(Clone)]
enum US4 {
    US4_Listed(Rc<UH0>),
    US4_Iana,
}
#[derive(Clone)]
enum US6 {
    US6_OverBudget(i32, i32, i32),
}
#[derive(Clone)]
enum US7 {
    US7_OverRuled(i32, i32, i32),
}
#[derive(Clone)]
enum US9 {
    US9_Hashtag,
    US9_Mention,
    US9_Cashtag,
    US9_Autolink,
}
#[derive(Clone)]
enum US8 {
    US8_Rewritten(US9, i32, i32, Rc<str>),
}
#[derive(Clone)]
enum US5 {
    US5_BudgetFinding(US6),
    US5_RuledFinding(US7),
    US5_RewriteFinding(US8),
}
#[derive(Clone)]
enum UH4 {
    UH4_Nil,
    UH4_Cons(US5, Rc<UH4>),
}
#[derive(Clone)]
enum UH5 {
    UH5_Nil,
    UH5_Cons(i32, Rc<str>, Rc<UH5>),
}
#[derive(Clone)]
enum UH6 {
    UH6_Nil,
    UH6_Cons(i32, Rc<str>, Rc<UH6>),
}
#[derive(Clone)]
enum UH7 {
    UH7_Nil,
    UH7_Cons(Rc<UH3>, Rc<UH7>),
}
#[derive(Clone)]
enum UH8 {
    UH8_Nil,
    UH8_Cons(Rc<str>, Rc<UH0>, Rc<UH8>),
}
#[derive(Clone)]
enum US10 {
    US10_Some(Rc<UH0>, Rc<UH0>),
    US10_None,
}
#[derive(Clone)]
enum US11 {
    US11_Flat(Rc<str>, Rc<UH0>),
    US11_NotFlat,
}
#[derive(Clone)]
enum US12 {
    US12_Some(Rc<UH3>, Rc<UH3>),
    US12_None,
}
#[derive(Clone)]
enum US13 {
    US13_Some(Rc<UH3>),
    US13_None,
}
#[derive(Clone)]
enum US14 {
    US14_Body(Rc<UH0>),
    US14_NoHeader,
}
pub struct Mut1 { pub l0: Rc<str> }
#[derive(Clone)]
enum UH9 {
    UH9_Nil,
    UH9_Cons(US9, i32, i32, Rc<str>, Rc<UH9>),
}
#[derive(Clone)]
enum UH10 {
    UH10_Nil,
    UH10_Cons(Rc<UH9>, Rc<UH10>),
}
#[derive(Clone)]
enum US15 {
    US15_Some(US9, Rc<UH3>, Rc<UH3>),
    US15_None,
}
#[derive(Clone)]
enum UH11 {
    UH11_Nil,
    UH11_Cons(Rc<str>, i32, Rc<UH11>),
}
#[derive(Clone)]
enum US16 {
    US16_CodeKind,
    US16_DataKind,
    US16_TemplateKind,
    US16_TypeKind,
    US16_TestKind,
}
#[derive(Clone)]
enum UH12 {
    UH12_Nil,
    UH12_Cons(US16, bool, i32, Rc<UH12>),
}
#[derive(Clone)]
enum US17 {
    US17_Some(US16),
    US17_None,
}
fn command_line_argument_count_1() -> i32 {
    let mut backend: usize = std::env::args().count();
    let x_v1: i32 = ((backend) as i32);
    let mut v2: i32 = x_v1.wrapping_sub(1i32);
    v2
}
fn command_line_argument_2(mut v0: i32) -> Rc<str> {
    let x_v1: i32 = v0.wrapping_add(1i32);
    let x_v2: usize = ((x_v1) as usize);
    let mut v3: Rc<str> = Rc::<str>::from(std::env::args().nth(x_v2).unwrap_or_default());
    v3
}
fn arguments_from_0(mut index_v0: i32) -> Rc<UH0> {
    let mut v1: bool = index_v0 >= 0i32;
    let mut v4: bool = if v1 {
        let mut v2: i32 = command_line_argument_count_1();
        let mut v3: bool = index_v0 < v2;
        v3
    } else {
        false
    };
    let mut v8: US0 = if v4 {
        let mut v5: Rc<str> = command_line_argument_2(index_v0);
        US0::US0_Some(v5)
    } else {
        US0::US0_None
    };
    match v8 {
        US0::US0_None => {
            { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) }
        }
        US0::US0_Some(argument) => {
            let mut argument: Rc<str> = argument;
            let index_v11: i32 = index_v0.wrapping_add(1i32);
            let mut v12: Rc<UH0> = arguments_from_0(index_v11);
            Rc::new(UH0::UH0_Cons(argument, v12))
        }
    }
}
fn stale_line_5(mut b: Rc<str>) -> Rc<str> {
    let mut v2: Rc<str> = string_concat(&["cell-budget: stale for ", &*b, "; regenerate (SpiralCompiler --backend Rust cell_budget_cli.spi cell_budget_cli.rs in apps/cells/budget, then cargo build --release)"]);
    v2
}
fn method4(mut v0: Rc<UH1>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(path, _, v3) => {
                let mut path: Rc<str> = path;
                let mut v3: Rc<UH1> = v3;
                let mut backend: Rc<str> = stale_line_5(path);
                eprintln!("{}", backend);
                v0 = v3;
                continue;
            }
            UH1::UH1_Nil => {
                return ();
            }
        }
        return ();
    }
}
fn spiral_root_6() -> Rc<str> {
    let mut v0: Rc<str> = cells_budget_root();
    v0
}
fn file_exists_8(mut backend_v0: Rc<str>) -> bool {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut path_buf: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let mut v8: bool = path_buf.clone().exists();
    if v8 {
        let v10: bool = path_buf.is_file();
        v10
    } else {
        false
    }
}
fn method14(mut v0: Option<Rc<str>>) -> Option<Rc<str>> {
    v0
}
fn closure0() -> Rc<dyn Fn((Rc<str>)) -> US0> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((Rc<str>)) -> US0> = Rc::new(move |mut v0: (Rc<str>)| -> US0 {
        let mut v1: Rc<str> = (v0);
        US0::US0_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn get_file_name_13(mut backend_v0: Rc<str>) -> Rc<str> {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut v6: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let mut v8: Option<&std::ffi::OsStr> = v6.file_name();
    let v10: bool = true; let _optionm_map_ = v8.map(|x| { //;
    let mut v12: &std::ffi::OsStr = x;
    let mut v14: std::ffi::OsString = v12.to_os_string();
    let v16: Option<&str> = v14.to_str();
    let x_v18: &str = v16.unwrap();
    let backend_v20: std::string::String = String::from(x_v18);
    let mut result: Rc<str> = Rc::<str>::from(String::as_str(&backend_v20));
    let v24: bool = true; result });
    let backend_v26: Option<Rc<str>> = _optionm_map_;
    let x_v27: Option<Rc<str>> = method14(backend_v26);
    let mut v28: Rc<dyn Fn((Rc<str>)) -> US0> = closure0();
    let mut backend_v29: Option<US0> = x_v27.map(|x| v28(x));
    let v31: US0 = US0::US0_None;
    let mut value: US0 = v31.clone();
    let v33: US0 = backend_v29.unwrap_or(value);
    match v33 {
        US0::US0_None => {
            let v35: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v35
        }
        US0::US0_Some(x_v34) => {
            let x_v34: Rc<str> = x_v34;
            x_v34
        }
    }
}
fn method16(mut v0: std::path::PathBuf) -> std::path::PathBuf {
    v0
}
fn directory_get_parent_15(mut backend_v0: Rc<str>) -> Option<Rc<str>> {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut path_buf_v6: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let parent_v8: Option<std::path::PathBuf> = path_buf_v6.parent().map(std::path::PathBuf::from);
    let v10: bool = true; let _optionm_map_ = parent_v8.map(|x| { //;
    let x_v12: std::path::PathBuf = x;
    let mut path_buf_v13: std::path::PathBuf = method16(x_v12.clone());
    let x_v15: std::path::Display = path_buf_v13.display();
    let backend_v17: std::string::String = format!("{}", x_v15);
    let mut result: Rc<str> = Rc::<str>::from(String::as_str(&backend_v17));
    let v21: bool = true; result });
    let v23: Option<Rc<str>> = _optionm_map_;
    v23
}
fn closure1() -> Rc<dyn Fn(std::io::Error) -> Rc<str>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(std::io::Error) -> Rc<str>> = Rc::new(move |mut v0: std::io::Error| -> Rc<str> {
        let mut v1: Rc<str> = Rc::<str>::from({ struct W<T>(T); trait D { fn s(&self) -> String; } impl<T: std::fmt::Debug> D for &W<T> { fn s(&self) -> String { format!("{:?}", self.0) } } trait P { fn s(&self) -> String; } impl<T> P for W<T> { fn s(&self) -> String { String::from("<std::io::Error>") } } (&&W(&v0)).s() });
        v1
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method17() -> Rc<dyn Fn(std::io::Error) -> Rc<str>> {
    closure1()
}
fn ok_c2() -> Rc<dyn Fn(std::path::PathBuf) -> US1> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(std::path::PathBuf) -> US1> = Rc::new(move |mut v0: std::path::PathBuf| -> US1 {
        US1::US1_Ok(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method18() -> Rc<dyn Fn(std::path::PathBuf) -> US1> {
    ok_c2()
}
fn error_c3() -> Rc<dyn Fn(Rc<str>) -> US1> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> US1> = Rc::new(move |mut v0: Rc<str>| -> US1 {
        US1::US1_Error(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method19() -> Rc<dyn Fn(Rc<str>) -> US1> {
    error_c3()
}
fn method20(mut x_v0: Rc<str>, mut x_v1: Rc<str>) -> Rc<str> {
    let x_v3: &str = &*x_v0;
    let backend_v5: std::string::String = String::from(x_v3);
    let mut v7: std::path::PathBuf = std::path::PathBuf::from(backend_v5);
    let x_v9: &str = &*x_v1;
    let mut v11: std::string::String = String::from(x_v9);
    let x_v13: std::path::PathBuf = v7.join(v11);
    let mut path_buf: std::path::PathBuf = method16(x_v13);
    let x_v16: std::path::Display = path_buf.display();
    let backend_v18: std::string::String = format!("{}", x_v16);
    let mut v20: Rc<str> = Rc::<str>::from(String::as_str(&backend_v18));
    v20
}
fn run_12(mut v0: Rc<str>, mut v1: Rc<dyn Fn(u8) -> Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>>>, mut v2: u8, mut x_v3: Rc<str>, mut path: Rc<str>) -> Result<std::path::PathBuf, std::io::Error> {
    let mut name: Rc<str> = get_file_name_13(path.clone());
    let backend_v6: Option<Rc<str>> = directory_get_parent_15(path.clone());
    let x_v7: Option<Rc<str>> = method14(backend_v6);
    let mut v8: Rc<dyn Fn((Rc<str>)) -> US0> = closure0();
    let mut backend_v9: Option<US0> = x_v7.map(|x| v8(x));
    let mut v11: US0 = US0::US0_None;
    let mut value: US0 = v11.clone();
    let parent_v13: US0 = backend_v9.unwrap_or(value);
    let mut v14: bool = v2 >= 11u8;
    if v14 {
        let a_v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / "); } LIT.with(|lit| lit.clone()) };
        let b_v16: Rc<str> = Rc::<str>::from(format!("path: {} / n: {} / path': {} / name: {}", v0, v2, path, name));
        let x_v17: Rc<str> = string_concat(&[&*a_v15, &*b_v16]);
        let v19: std::io::Error = std::io::Error::new(std::io::ErrorKind::Other, &*x_v17);
        let v21: Result<std::path::PathBuf, std::io::Error> = Err(v19);
        v21
    } else {
        match parent_v13 {
            US0::US0_Some(parent_v22) => {
                let parent_v22: Rc<str> = parent_v22;
                let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                let v24: bool = path != v23 ;
                if v24 {
                    let v25: u8 = v2.wrapping_add(1u8);
                    let mut v26: Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>> = v1(v25);
                    let mut v27: Result<std::path::PathBuf, std::io::Error> = v26(parent_v22);
                    let mut fn_v28: Rc<dyn Fn(std::io::Error) -> Rc<str>> = method17();
                    let backend_v30: Result<std::path::PathBuf, Rc<str>> = v27.map_err(|x| fn_v28(x));
                    let mut ok: Rc<dyn Fn(std::path::PathBuf) -> US1> = method18();
                    let mut error: Rc<dyn Fn(Rc<str>) -> US1> = method19();
                    let v33: US1 = match backend_v30 { Ok(x) => ok(x), Err(e) => error(e) };
                    match v33 {
                        US1::US1_Error(error_) => {
                            let mut error_: Rc<str> = error_;
                            let a_v49: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / "); } LIT.with(|lit| lit.clone()) };
                            let b_v50: Rc<str> = Rc::<str>::from(format!("error': {} / error: {} / name: {}", error_, x_v3, name));
                            let x_v51: Rc<str> = string_concat(&[&*a_v49, &*b_v50]);
                            let v53: std::io::Error = std::io::Error::new(std::io::ErrorKind::Other, &*x_v51);
                            let v55: Result<std::path::PathBuf, std::io::Error> = Err(v53);
                            v55
                        }
                        US1::US1_Ok(parent_) => {
                            let mut parent_: std::path::PathBuf = parent_;
                            let mut path_buf: std::path::PathBuf = method16(parent_);
                            let backend_v37: std::path::Display = path_buf.display();
                            let x_v38: Rc<str> = Rc::<str>::from(format!("{}", backend_v37));
                            let x_v39: Rc<str> = method20(x_v38, name);
                            let x_v41: &str = &*x_v39;
                            let backend_v43: std::string::String = String::from(x_v41);
                            let v45: std::path::PathBuf = std::path::PathBuf::from(backend_v43);
                            let v47: Result<std::path::PathBuf, std::io::Error> = Ok(v45);
                            v47
                        }
                    }
                } else {
                    let a_v58: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / run / The file or directory is not a reparse point. / "); } LIT.with(|lit| lit.clone()) };
                    let b_v59: Rc<str> = Rc::<str>::from(format!("path: {} / error: {} / path': {} / name: {}", v0, x_v3, path, name));
                    let x_v60: Rc<str> = string_concat(&[&*a_v58, &*b_v59]);
                    let v62: std::io::Error = std::io::Error::new(std::io::ErrorKind::Other, &*x_v60);
                    let v64: Result<std::path::PathBuf, std::io::Error> = Err(v62);
                    v64
                }
            }
            _ => {
                let a_v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / run / The file or directory is not a reparse point. / "); } LIT.with(|lit| lit.clone()) };
                let b_v67: Rc<str> = Rc::<str>::from(format!("path: {} / error: {} / path': {} / name: {}", v0, x_v3, path, name));
                let x_v68: Rc<str> = string_concat(&[&*a_v66, &*b_v67]);
                let v70: std::io::Error = std::io::Error::new(std::io::ErrorKind::Other, &*x_v68);
                let v72: Result<std::path::PathBuf, std::io::Error> = Err(v70);
                v72
            }
        }
    }
}
fn closure5(mut v0: Rc<str>, mut v1: u8) -> Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>> {
    Rc::new(move |mut v2: Rc<str>| -> Result<std::path::PathBuf, std::io::Error> {
        method11(v0.clone(), v1, v2)
    })
}
fn closure4(mut v0: Rc<str>) -> Rc<dyn Fn(u8) -> Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>>> {
    Rc::new(move |mut v1: u8| -> Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>> {
        closure5(v0.clone(), v1)
    })
}
fn method11(mut backend_v0: Rc<str>, mut backend_v1: u8, mut backend_v2: Rc<str>) -> Result<std::path::PathBuf, std::io::Error> {
    let mut result_v4: Result<std::path::PathBuf, std::io::Error> = std::fs::read_link(&*backend_v2);
    let mut fn_v5: Rc<dyn Fn(std::io::Error) -> Rc<str>> = method17();
    let backend_v7: Result<std::path::PathBuf, Rc<str>> = result_v4.map_err(|x| fn_v5(x));
    let mut ok: Rc<dyn Fn(std::path::PathBuf) -> US1> = method18();
    let mut error_v9: Rc<dyn Fn(Rc<str>) -> US1> = method19();
    let result_v10: US1 = match backend_v7 { Ok(x) => ok(x), Err(e) => error_v9(e) };
    match result_v10 {
        US1::US1_Error(error_v14) => {
            let error_v14: Rc<str> = error_v14;
            let ___v15: Rc<dyn Fn(u8) -> Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>>> = closure4(backend_v0.clone());
            run_12(backend_v0, ___v15, backend_v1, error_v14, backend_v2)
        }
        US1::US1_Ok(x) => {
            let mut x: std::path::PathBuf = x;
            let mut v13: Result<std::path::PathBuf, std::io::Error> = Ok(x);
            v13
        }
    }
}
fn directory_exists_21(mut backend_v0: Rc<str>) -> bool {
    let mut x: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x);
    let mut path: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let mut v8: bool = path.clone().exists();
    if v8 {
        let v10: bool = path.is_dir();
        v10
    } else {
        false
    }
}
fn read_link_10(mut run: Rc<str>) -> Result<std::path::PathBuf, std::io::Error> {
    let mut v1: bool = directory_exists_21(run.clone());
    if v1 {
        let mut v3: Result<std::path::PathBuf, std::io::Error> = std::fs::read_link(&*run);
        v3
    } else {
        let n_v4: u8 = 0u8;
        method11(run.clone(), n_v4, run.clone())
    }
}
fn method22(mut v0: Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    v0
}
fn closure6() -> Rc<dyn Fn((std::path::PathBuf)) -> US2> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((std::path::PathBuf)) -> US2> = Rc::new(move |mut v0: (std::path::PathBuf)| -> US2 {
        let mut v1: std::path::PathBuf = (v0);
        US2::US2_Some(v1)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn normalize_path_9(mut path: Rc<str>) -> Rc<str> {
    let mut v1: bool = &*path == "";
    if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v2
    } else {
        let mut v3: Result<std::path::PathBuf, std::io::Error> = read_link_10(path.clone());
        let backend_v5: Option<std::path::PathBuf> = v3.ok();
        let x_v6: Option<std::path::PathBuf> = method22(backend_v5);
        let mut v7: Rc<dyn Fn((std::path::PathBuf)) -> US2> = closure6();
        let mut backend_v8: Option<US2> = x_v6.map(|x| v7(x));
        let v10: US2 = US2::US2_None;
        let mut value: US2 = v10.clone();
        let mut v12: US2 = backend_v8.unwrap_or(value);
        let result_v19: Rc<str> = match v12 {
            US2::US2_None => {
                path.clone()
            }
            US2::US2_Some(path_buf_v13) => {
                let mut path_buf_v13: std::path::PathBuf = path_buf_v13;
                let mut path_buf_v14: std::path::PathBuf = method16(path_buf_v13);
                let backend_v16: std::path::Display = path_buf_v14.display();
                let x_v17: Rc<str> = Rc::<str>::from(format!("{}", backend_v16));
                x_v17
            }
        };
        let mut v20: bool = &*result_v19 == "";
        let result_v21: Rc<str> = if v20 {
            path.clone()
        } else {
            result_v19
        };
        let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\\\?\\"); } LIT.with(|lit| lit.clone()) };
        let v23: bool = result_v21.starts_with(&*search);
        let mut result_: Rc<str> = if v23 {
            let v24: i32 = (result_v21.clone().len() as i32);
            let backend_v25: i32 = v24.wrapping_sub(4i32);
            let x_v26: usize = ((4i32) as usize);
            let backend_v27: i32 = 4i32.wrapping_add(backend_v25);
            let x_v28: usize = ((backend_v27) as usize);
            let v29: Rc<str> = Rc::<str>::from(&(result_v21)[x_v26..x_v28]);
            v29
        } else {
            result_v21
        };
        let v31: i32 = (result_.clone().len() as i32);
        let v32: bool = v31 < 2i32;
        if v32 {
            path
        } else {
            let backend_v33: Rc<str> = string_slice(&result_.clone(), 0i32 as i64, 0i32 as i64);
            let mut a: Rc<str> = Rc::<str>::from(backend_v33.to_lowercase());
            let backend_v35: i32 = v31.wrapping_sub(1i32);
            let mut b: Rc<str> = string_slice(&result_, 1i32 as i64, backend_v35 as i64);
            let backend_v37: Rc<str> = string_concat(&[&*a, &*b]);
            let mut old: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\"); } LIT.with(|lit| lit.clone()) };
            let mut new: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
            let v40: Rc<str> = Rc::<str>::from(backend_v37.replace(&*old, &*new));
            v40
        }
    }
}
fn closure7() -> Rc<dyn Fn((u8)) -> Rc<str>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((u8)) -> Rc<str>> = Rc::new(move |mut v0: (u8)| -> Rc<str> {
        let mut v1: u8 = (v0);
        let mut v3: std::string::String = format!("{:02x}", v1);
        let mut v5: Rc<str> = Rc::<str>::from(String::as_str(&v3));
        v5
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method23(mut v0: Vec<Rc<str>>) -> Vec<Rc<str>> {
    v0
}
fn method24(mut v0: Rc<Vec<Rc<str>>>, mut backend: i32, mut v2: Rc<UH0>) -> Rc<UH0> {
    loop {
        let mut v3: bool = backend < 0i32;
        if v3 {
            return v2;
        } else {
            let mut x: usize = ((backend) as usize);
            let mut item: Rc<str> = (v0)[x].clone();
            let mut i: i32 = backend.wrapping_sub(1i32);
            let mut acc: Rc<UH0> = Rc::new(UH0::UH0_Cons(item, v2));
            (backend, v2) = (i, acc);
            continue;
        }
    }
}
fn method25() -> Rc<str> {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    v0
}
fn method26(mut v0: Rc<RefCell<Vec<Rc<str>>>>, mut v1: Rc<UH0>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                v0.borrow_mut().push(v3);
                let mut s: i32 = v2.wrapping_add(1i32);
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn stale_7(mut a_v0: Rc<str>, mut b: Rc<str>, mut v2: Rc<str>) -> bool {
    let path_v4: Rc<str> = string_concat(&[&*a_v0, "/", &*b]);
    let mut v5: bool = file_exists_8(path_v4.clone());
    if v5 {
        let path_v6: Rc<str> = normalize_path_9(path_v4);
        let mut v8: Result<std::fs::File, std::io::Error> = std::fs::File::open(&*path_v6);
        let mut file: std::fs::File = v8.unwrap();
        let reader_v12: std::io::BufReader<std::fs::File> = std::io::BufReader::new(file);
        let mut reader_v14: std::io::BufReader<std::io::BufReader<std::fs::File>> = std::io::BufReader::new(reader_v12);
        let v16: bool = true; let mut reader_v14 = reader_v14;
        let v18: bool = true; let result : sha2::Sha256 = sha2::Digest::new();
        let mut hasher: sha2::Sha256 = result;
        let v22: bool = true; let mut hasher = hasher;
        let x_v23: usize = ((0i32) as usize);
        let mut buffer: _ = [0u8; 1024i32 as usize];
        let mut v27: bool = true; loop { // rust.loop 1;
        let v29: bool = true; let mut buffer = buffer;
        let count_v31: Result<usize, std::io::Error> = std::io::Read::read(&mut reader_v14, &mut buffer);
        let count_v33: usize = count_v31.unwrap();
        let v34: bool = count_v33 == x_v23 ;
        let v37: bool = if v34 {
            let v36: bool = true; break ();
            true
        } else {
            false
        };
        let x_v38: usize = ((count_v33) as usize);
        let backend_v39: usize = (x_v38.clone());
        let backend_v41: usize = buffer.len();
        let v42: bool = backend_v39 == backend_v41 ;
        let v47: &_ = if v42 {
            let v44: &_ = &buffer[x_v23..];
            v44
        } else {
            let v46: &_ = &buffer[x_v23..x_v38];
            v46
        };
        let v49: bool = true; sha2::Digest::update(&mut hasher, v47);
        let v51: bool = true; } // rust.loop 3;
        let v53: &[u8] = &sha2::Digest::finalize(hasher);
        let v55: Vec<u8> = v53.iter().map(|x| *x).collect::<Vec<_>>();
        let mut v57: Rc<dyn Fn((u8)) -> Rc<str>> = closure7();
        let backend_v58: Vec<Rc<str>> = v55.iter().map(|x| v57(x.clone())).collect::<Vec<_>>();
        let mut vec: Vec<Rc<str>> = method23(backend_v58);
        let backend_v60: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec(vec);
        let backend_v61: Rc<Vec<Rc<str>>> = Rc::new((backend_v60).sa_to_vec());
        let backend_v62: usize = (backend_v61).len();
        let x_v63: i32 = ((backend_v62) as i32);
        let i_v64: i32 = x_v63.wrapping_sub(1i32);
        let acc_v65: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let backend_v66: Rc<UH0> = method24(backend_v61, i_v64, acc_v65);
        let backend_v67: Rc<str> = method25();
        let acc_v68: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
        let mut s: i32 = 0i32;
        let v70: i32 = method26(acc_v68.clone(), backend_v66, s);
        let backend_v71: Rc<Vec<Rc<str>>> = Rc::new(acc_v68.borrow().clone());
        let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v71).as_ref().clone());
        let x_v73: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*backend_v67));
        let v74: Result<Rc<str>, std::io::Error> = Ok::<Rc<str>, std::io::Error>(x_v73);
        let v76: Rc<str> = v74.unwrap();
        let v77: bool = &*v76 != &*v2;
        v77
    } else {
        false
    }
}
fn warned_stale_3() -> () {
    let mut root: Rc<str> = spiral_root_6();
    let mut v1: bool = &*root != "";
    let mut v5: bool = if v1 {
        let s_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/budget/cell_budget_cli.spi"); } LIT.with(|lit| lit.clone()) };
        let s_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("c9f111ed6e7cb30ae1dccac86c8b3434240480e8fc11a2c9287a71e363c73cb8"); } LIT.with(|lit| lit.clone()) };
        stale_7(root.clone(), s_v2, s_v3)
    } else {
        false
    };
    let mut v11: Rc<UH1> = if v5 {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/budget/cell_budget_cli.spi"); } LIT.with(|lit| lit.clone()) };
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("c9f111ed6e7cb30ae1dccac86c8b3434240480e8fc11a2c9287a71e363c73cb8"); } LIT.with(|lit| lit.clone()) };
        let mut v8: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        Rc::new(UH1::UH1_Cons(v6, v7, v8))
    } else {
        { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) }
    };
    let mut v15: bool = if v1 {
        let s_v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget_ruled.spi"); } LIT.with(|lit| lit.clone()) };
        let s_v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("654c75d763f70de336adf716d39cbfbd7f226e9a2b295f569900a22e267c80a5"); } LIT.with(|lit| lit.clone()) };
        stale_7(root.clone(), s_v12, s_v13)
    } else {
        false
    };
    let v19: Rc<UH1> = if v15 {
        let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget_ruled.spi"); } LIT.with(|lit| lit.clone()) };
        let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("654c75d763f70de336adf716d39cbfbd7f226e9a2b295f569900a22e267c80a5"); } LIT.with(|lit| lit.clone()) };
        Rc::new(UH1::UH1_Cons(v16, v17, v11))
    } else {
        v11
    };
    let v23: bool = if v1 {
        let s_v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget.spi"); } LIT.with(|lit| lit.clone()) };
        let s_v21: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("61655998e9573c60080ea7c3fa0d9673f07e0c7c67bdde9a7e926029f9c2c731"); } LIT.with(|lit| lit.clone()) };
        stale_7(root, s_v20, s_v21)
    } else {
        false
    };
    let mut v27: Rc<UH1> = if v23 {
        let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget.spi"); } LIT.with(|lit| lit.clone()) };
        let v25: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("61655998e9573c60080ea7c3fa0d9673f07e0c7c67bdde9a7e926029f9c2c731"); } LIT.with(|lit| lit.clone()) };
        Rc::new(UH1::UH1_Cons(v24, v25, v19))
    } else {
        v19
    };
    method4(v27)
}
fn closure8(mut v0: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    Rc::new(move |mut v1: Rc<UH0>| -> US3 {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                let mut v5: bool = &*v3 == "--version";
                if v5 {
                    US3::US3_Some(v0)
                } else {
                    let mut v7: i32 = v0.wrapping_add(1i32);
                    let mut v8: Rc<dyn Fn(Rc<UH0>) -> US3> = method27(v7);
                    v8(v4)
                }
            }
            UH0::UH0_Nil => {
                US3::US3_None
            }
        }
    })
}
fn method27(mut v0: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    closure8(v0)
}
fn printed_stamps_28() -> i32 {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("61655998e9573c60080ea7c3fa0d9673f07e0c7c67bdde9a7e926029f9c2c731  apps/cells/spi/cell_budget.spi"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v0);
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("654c75d763f70de336adf716d39cbfbd7f226e9a2b295f569900a22e267c80a5  apps/cells/spi/cell_budget_ruled.spi"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v1);
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("c9f111ed6e7cb30ae1dccac86c8b3434240480e8fc11a2c9287a71e363c73cb8  apps/cells/budget/cell_budget_cli.spi"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v2);
    0i32
}
fn closure9(mut v0: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    Rc::new(move |mut v1: Rc<UH0>| -> US3 {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                let mut v5: bool = &*v3 == "--check";
                if v5 {
                    US3::US3_Some(v0)
                } else {
                    let mut v7: i32 = v0.wrapping_add(1i32);
                    let mut v8: Rc<dyn Fn(Rc<UH0>) -> US3> = method29(v7);
                    v8(v4)
                }
            }
            UH0::UH0_Nil => {
                US3::US3_None
            }
        }
    })
}
fn method29(mut v0: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    closure9(v0)
}
fn closure10(mut v0: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    Rc::new(move |mut v1: Rc<UH0>| -> US3 {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                let mut v5: bool = &*v3 == "--granular";
                if v5 {
                    US3::US3_Some(v0)
                } else {
                    let mut v7: i32 = v0.wrapping_add(1i32);
                    let mut v8: Rc<dyn Fn(Rc<UH0>) -> US3> = method30(v7);
                    v8(v4)
                }
            }
            UH0::UH0_Nil => {
                US3::US3_None
            }
        }
    })
}
fn method30(mut v0: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    closure10(v0)
}
fn method31(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method31(v3, s);
            let mut v5: bool = &*v2 != "--check";
            let mut v7: bool = if v5 {
                let mut v6: bool = &*v2 != "--granular";
                v6
            } else {
                false
            };
            if v7 {
                Rc::new(UH0::UH0_Cons(v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn method33(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method33(v3, s);
            Rc::new(UH0::UH0_Cons(v2, v4))
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn method35(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method35(v3, s);
            let mut v5: bool = &*v2 != "";
            if v5 {
                Rc::new(UH0::UH0_Cons(v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn method37(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let mut v2: Rc<str> = v2;
                let mut v3: Rc<UH0> = v3;
                let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn method38(mut v0: i32, mut v1: &Rc<RefCell<Mut0>>) -> bool {
    let mut v2: i32 = v1.borrow().l0;
    let mut v3: bool = v2 < v0;
    v3
}
fn split_list_36(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> Rc<UH0> {
    let mut v2: i32 = (backend_v0.clone().len() as i32);
    let mut v3: bool = v2 == 0i32;
    if v3 {
        let mut v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        Rc::new(UH0::UH0_Cons(backend_v1, v4))
    } else {
        let mut v6: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v1.split(&*backend_v0).map(|x| Rc::<str>::from(x)).collect::<Vec<Rc<str>>>()));
        let mut v7: i32 = (v6.borrow().len() as i32);
        let mut v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut s_v9: Rc<RefCell<Mut0>> = Rc::new(RefCell::new(Mut0 { l0: 0i32, l1: v8 }));
        while method38(v7, &s_v9) {
            let i_v11: i32 = s_v9.borrow().l0;
            let mut v12: Rc<UH0> = s_v9.borrow().l1.clone();
            let mut v13: Rc<str> = v6.borrow()[i_v11 as usize].clone();
            let mut v14: i32 = i_v11.wrapping_add(1i32);
            let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v12));
            s_v9.borrow_mut().l0 = v14;
            s_v9.borrow_mut().l1 = v15;
            ()
        };
        let v16: Rc<UH0> = s_v9.borrow().l1.clone();
        let s_v17: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        method37(v16, s_v17)
    }
}
fn files_of_34(mut v0: Rc<str>) -> Rc<UH0> {
    let s_v1: Rc<str> = cells_budget_walk(&*v0);
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<UH0> = split_list_36(separator, s_v1);
    let s_v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method35(v3, s_v4)
}
fn method32(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(path, v3) => {
            let mut path: Rc<str> = path;
            let mut v3: Rc<UH0> = v3;
            let s_v4: Rc<UH0> = method32(v3, s_v1);
            let mut v5: Rc<UH0> = files_of_34(path);
            method33(v5, s_v4)
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn method40(mut v0: Rc<UH2>, mut s: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v0) {
        UH2::UH2_Cons(v2, v3, v4) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<str> = v3;
            let mut v4: Rc<UH2> = v4;
            let mut v5: Rc<UH2> = method40(v4, s);
            Rc::new(UH2::UH2_Cons(v2, v3, v5))
        }
        UH2::UH2_Nil => {
            s
        }
    }
}
fn row_of_43(mut s_v0: Rc<str>) -> (Rc<str>, Rc<str>) {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator.clone(), s_v0.clone());
    match Rc::unwrap_or_clone(v2) {
        UH0::UH0_Cons(v3, backend_v4) => {
            let mut v3: Rc<str> = v3;
            let backend_v4: Rc<UH0> = backend_v4;
            let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
            let s_v6: i32 = 0i32;
            let mut v7: i32 = method26(acc.clone(), backend_v4, s_v6);
            let mut backend_v8: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
            let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v8).as_ref().clone());
            let v10: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*separator));
            (v3, v10)
        }
        UH0::UH0_Nil => {
            let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            (v11, s_v0)
        }
    }
}
fn method42(mut v0: Rc<UH0>, mut s: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(row, v3) => {
            let mut row: Rc<str> = row;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH2> = method42(v3, s);
            let (mut v5, mut v6): (Rc<str>, Rc<str>) = row_of_43(row);
            Rc::new(UH2::UH2_Cons(v5, v6, v4))
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn method44(mut v0: Vec<u8>) -> Vec<u8> {
    v0
}
fn method48(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method48(v3, s);
            let mut v5: bool = &*v2 != "";
            if v5 {
                Rc::new(UH0::UH0_Cons(v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn lines_of_47(mut s_v0: Rc<str>) -> Rc<UH0> {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method48(v2, s_v3)
}
fn tail_after_53(mut backend_v0: i32, mut backend_v1: Rc<str>) -> Rc<str> {
    let mut n: i32 = (backend_v1.clone().len() as i32);
    let mut v3: bool = backend_v0 >= n;
    if v3 {
        let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v4
    } else {
        let backend_v5: i32 = n.wrapping_sub(backend_v0);
        let x_v6: usize = ((backend_v0) as usize);
        let backend_v7: i32 = backend_v0.wrapping_add(backend_v5);
        let x_v8: usize = ((backend_v7) as usize);
        let mut v9: Rc<str> = Rc::<str>::from(&(backend_v1)[x_v6..x_v8]);
        v9
    }
}
fn method55(mut v0: Rc<str>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let mut v3: bool = v2 >= v1;
        if v3 {
            return v1;
        } else {
            let mut v4: u8 = v0.clone().as_bytes()[v2 as usize];
            let mut v5: bool = v4 == b' ';
            let mut v7: bool = if v5 {
                true
            } else {
                let mut v6: bool = v4 == b'\t';
                v6
            };
            if v7 {
                let mut i: i32 = v2.wrapping_add(1i32);
                v2 = i;
                continue;
            } else {
                return v2;
            }
        }
    }
}
fn method56(mut v0: Rc<Vec<char>>, mut v1: i32, mut backend: i32, mut v3: Rc<UH3>) -> Rc<UH3> {
    loop {
        let mut v4: bool = backend >= v1;
        if v4 {
            return v3;
        } else {
            let mut x: usize = ((backend) as usize);
            let mut item: char = (v0)[x].clone();
            let mut i: i32 = backend.wrapping_add(1i32);
            let mut v8: u32 = u32::from(item);
            let mut v9: i32 = (v8 as i32);
            let mut acc: Rc<UH3> = Rc::new(UH3::UH3_Cons(v9, v3));
            (backend, v3) = (i, acc);
            continue;
        }
    }
}
fn method59(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<UH3> = v3;
                let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn run_while_58(mut f: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>, mut v2: Rc<UH3>) -> (Rc<UH3>, Rc<UH3>) {
    loop {
        match &*v1 {
            UH3::UH3_Nil => {
                let s_v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let mut v4: Rc<UH3> = method59(v2, s_v3);
                let mut v5: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                return (v4, v5);
            }
            _ => {
                match &*v1 {
                    UH3::UH3_Cons(v6, cps) => {
                        let mut v6: i32 = *v6;
                        let mut cps: Rc<UH3> = cps.clone();
                        let mut v8: bool = f(v6);
                        if v8 {
                            let mut acc: Rc<UH3> = Rc::new(UH3::UH3_Cons(v6, v2));
                            (v1, v2) = (cps, acc);
                            continue;
                        } else {
                            let s_v12: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                            let mut v13: Rc<UH3> = method59(v2, s_v12);
                            return (v13, v1);
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
fn ascii_letter_62(mut v0: i32) -> bool {
    let mut v1: bool = v0 >= 65i32;
    let mut v3: bool = if v1 {
        let mut v2: bool = v0 <= 90i32;
        v2
    } else {
        false
    };
    if v3 {
        true
    } else {
        let mut v4: bool = v0 >= 97i32;
        if v4 {
            let mut v5: bool = v0 <= 122i32;
            v5
        } else {
            false
        }
    }
}
fn ascii_alnum_61(mut c: i32) -> bool {
    let mut v1: bool = ascii_letter_62(c);
    if v1 {
        true
    } else {
        let mut v2: bool = c >= 48i32;
        if v2 {
            let mut v3: bool = c <= 57i32;
            v3
        } else {
            false
        }
    }
}
fn word_char_60(mut c: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c);
    if v1 {
        true
    } else {
        let mut v2: bool = c == 95i32;
        v2
    }
}
fn closure11() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        let mut v1: bool = word_char_60(v0);
        if v1 {
            true
        } else {
            let mut v2: bool = v0 == 39i32;
            v2
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn ident_run_57(mut cps: Rc<UH3>) -> (Rc<UH3>, Rc<UH3>) {
    let mut f: Rc<dyn Fn(i32) -> bool> = closure11();
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut v3, mut v4): (Rc<UH3>, Rc<UH3>) = run_while_58(f, cps, acc);
    (v3, v4)
}
fn nominal_name_54(mut backend_v0: Rc<str>) -> Rc<UH3> {
    let len_v1: i32 = (backend_v0.clone().len() as i32);
    let i_v2: i32 = 0i32;
    let backend_v3: i32 = method55(backend_v0.clone(), len_v1, i_v2);
    let backend_v4: i32 = len_v1.wrapping_sub(1i32);
    let backend_v5: Rc<str> = string_slice(&backend_v0, backend_v3 as i64, backend_v4 as i64);
    let backend_v6: Rc<Vec<char>> = Rc::new((&*backend_v5).chars().collect());
    let backend_v7: Rc<Vec<char>> = Rc::new((backend_v6).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let mut backend_v8: usize = (backend_v7).len();
    let mut x: i32 = ((backend_v8) as i32);
    let i_v10: i32 = 0i32;
    let acc_v11: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut cps: Rc<UH3> = method56(backend_v7, x, i_v10, acc_v11);
    let (mut v13, mut v14): (Rc<UH3>, Rc<UH3>) = ident_run_57(cps);
    v13
}
fn first_point_63(mut v0: &Rc<UH3>) -> i32 {
    match &**v0 {
        UH3::UH3_Cons(v1, _) => {
            let mut v1: i32 = *v1;
            v1
        }
        UH3::UH3_Nil => {
            -1i32
        }
    }
}
fn nominal_line_64(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>, mut v2: i32) -> bool {
    let search_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":!"); } LIT.with(|lit| lit.clone()) };
    let mut v4: bool = backend_v0.starts_with(&*search_v3);
    let v10: bool = if v4 {
        let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v6: bool = backend_v1.starts_with(&*search_v5);
        if v6 {
            true
        } else {
            let search_v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
            let mut v8: bool = backend_v1.starts_with(&*search_v7);
            v8
        }
    } else {
        false
    };
    if v10 {
        let mut v11: bool = v2 >= 97i32;
        let mut v13: bool = if v11 {
            let mut v12: bool = v2 <= 122i32;
            v12
        } else {
            false
        };
        if v13 {
            true
        } else {
            let mut v14: bool = v2 == 95i32;
            v14
        }
    } else {
        false
    }
}
fn method66(mut v0: Rc<UH3>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(backend_v2, v3) => {
                let backend_v2: i32 = backend_v2;
                let mut v3: Rc<UH3> = v3;
                let mut v4: bool = backend_v2 >= 0i32;
                let mut v6: bool = if v4 {
                    let mut v5: bool = backend_v2 <= 1114111i32;
                    v5
                } else {
                    false
                };
                let v10: bool = if v6 {
                    let mut v7: bool = backend_v2 < 55296i32;
                    if v7 {
                        true
                    } else {
                        let mut v8: bool = backend_v2 > 57343i32;
                        v8
                    }
                } else {
                    false
                };
                let b_v17: Rc<str> = if v10 {
                    let c_v11: u32 = (backend_v2 as u32);
                    let mut v12: Option<char> = char::from_u32(c_v11);
                    let backend_v14: char = v12.unwrap();
                    let mut v15: Rc<str> = Rc::<str>::from(format!("{}", backend_v14));
                    v15
                } else {
                    let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v16
                };
                let mut s: Rc<str> = string_concat(&[&*a_v1, &*b_v17]);
                (v0, a_v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return a_v1;
            }
        }
    }
}
fn written_of_65(mut v0: Rc<UH3>) -> Rc<str> {
    let mut s: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method66(v0, s)
}
fn nominal_of_52(mut s: Rc<str>) -> US0 {
    let mut at: i32 = 2i32;
    let mut rest: Rc<str> = tail_after_53(at, s.clone());
    let mut name: Rc<UH3> = nominal_name_54(rest.clone());
    let mut first: i32 = first_point_63(&name);
    let mut v5: bool = nominal_line_64(s, rest, first);
    if v5 {
        let mut v6: Rc<str> = written_of_65(name);
        US0::US0_Some(v6)
    } else {
        US0::US0_None
    }
}
fn method51(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(line, v3) => {
                let mut line: Rc<str> = line;
                let mut v3: Rc<UH0> = v3;
                let mut v4: US0 = nominal_of_52(line);
                let mut s: Rc<UH0> = match v4 {
                    US0::US0_None => {
                        v1
                    }
                    US0::US0_Some(n) => {
                        let mut n: Rc<str> = n;
                        Rc::new(UH0::UH0_Cons(n, v1))
                    }
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn declared_nominals_50(mut backend_v0: Rc<str>) -> Rc<UH0> {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut old: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\r\n"); } LIT.with(|lit| lit.clone()) };
    let s_v3: Rc<str> = Rc::<str>::from(backend_v0.replace(&*old, &*separator));
    let mut v4: Rc<UH0> = split_list_36(separator, s_v3);
    let s_v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v6: Rc<UH0> = method51(v4, s_v5);
    let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method37(v6, s_v7)
}
fn nominals_wire_49(mut source: Rc<str>) -> Rc<str> {
    let backend_v1: Rc<UH0> = declared_nominals_50(source);
    let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let mut s: i32 = 0i32;
    let mut v4: i32 = method26(acc.clone(), backend_v1, s);
    let backend_v5: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
    let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v5).as_ref().clone());
    let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v8: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v7));
    v8
}
fn declared_46(mut source: Rc<str>) -> Rc<UH0> {
    let mut text: Rc<str> = nominals_wire_49(source);
    lines_of_47(text)
}
fn method68(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2;
            let mut v3: Rc<UH0> = v3;
            let s_v4: Rc<UH0> = method68(v3, s_v1);
            let mut v6: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v2);
            let mut v8: Vec<u8> = v6.unwrap();
            let mut bytes: Vec<u8> = method44(v8);
            let mut v11: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes);
            let backend_v13: std::string::String = v11.unwrap();
            let mut source: Rc<str> = Rc::<str>::from(String::as_str(&backend_v13));
            let v16: Rc<UH0> = declared_46(source);
            method33(v16, s_v4)
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn imported_67(mut v0: Rc<str>, mut v1: Rc<str>) -> Rc<UH0> {
    let mut text: Rc<str> = cells_budget_imports(&*v0, &*v1);
    let mut v3: Rc<UH0> = lines_of_47(text);
    let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method68(v3, s)
}
fn closure12(mut v0: Rc<str>, mut v1: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    Rc::new(move |mut v2: Rc<UH0>| -> US3 {
        match Rc::unwrap_or_clone(v2) {
            UH0::UH0_Cons(v4, v5) => {
                let mut v4: Rc<str> = v4;
                let mut v5: Rc<UH0> = v5;
                let mut v6: bool = &*v4 == &*v0;
                if v6 {
                    US3::US3_Some(v1)
                } else {
                    let mut v8: i32 = v1.wrapping_add(1i32);
                    let mut v9: Rc<dyn Fn(Rc<UH0>) -> US3> = method71(v0.clone(), v8);
                    v9(v5)
                }
            }
            UH0::UH0_Nil => {
                US3::US3_None
            }
        }
    })
}
fn method71(mut v0: Rc<str>, mut v1: i32) -> Rc<dyn Fn(Rc<UH0>) -> US3> {
    closure12(v0, v1)
}
fn method70(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let mut v2: Rc<str> = v2;
                let mut v3: Rc<UH0> = v3;
                let mut i: i32 = 0i32;
                let mut v5: Rc<dyn Fn(Rc<UH0>) -> US3> = method71(v2.clone(), i);
                let mut body: US3 = v5(v1.clone());
                let mut v7: bool = match body {
                    US3::US3_None => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let mut v8: bool = v7 != true;
                let mut s: Rc<UH0> = if v8 {
                    v1
                } else {
                    Rc::new(UH0::UH0_Cons(v2, v1))
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn distinct_69(mut v0: Rc<UH0>) -> Rc<UH0> {
    let s_v1: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v2: Rc<UH0> = method70(v0, s_v1);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method37(v2, s_v3)
}
fn nominals_of_45(mut path: Rc<str>, mut source: Rc<str>) -> Rc<str> {
    let mut v2: Rc<UH0> = declared_46(source.clone());
    let s_v3: Rc<UH0> = imported_67(path, source);
    let mut names: Rc<UH0> = method33(v2, s_v3);
    let backend_v5: Rc<UH0> = distinct_69(names);
    let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v7: i32 = 0i32;
    let mut v8: i32 = method26(acc.clone(), backend_v5, s_v7);
    let mut backend_v9: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
    let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v9).as_ref().clone());
    let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v12: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v11));
    v12
}
fn wire_list_73(mut s: Rc<str>) -> Rc<UH0> {
    let mut v1: bool = &*s == "";
    if v1 {
        { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) }
    } else {
        let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
        split_list_36(separator, s)
    }
}
fn method75(mut v0: Rc<UH4>, mut s: Rc<UH4>) -> Rc<UH4> {
    match Rc::unwrap_or_clone(v0) {
        UH4::UH4_Cons(v2, v3) => {
            let mut v2: US5 = v2;
            let mut v3: Rc<UH4> = v3;
            let mut v4: Rc<UH4> = method75(v3, s);
            Rc::new(UH4::UH4_Cons(v2, v4))
        }
        UH4::UH4_Nil => {
            s
        }
    }
}
fn method78(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3) => {
                let mut v2: US5 = v2;
                let mut v3: Rc<UH4> = v3;
                let mut s: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn weight_value_86(mut v0: i32) -> i32 {
    v0
}
fn run_point_92(mut c: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c == 45i32;
        v2
    };
    let mut v5: bool = if v3 {
        true
    } else {
        let mut v4: bool = c == 95i32;
        v4
    };
    if v5 {
        true
    } else {
        let mut v6: bool = c == 46i32;
        v6
    }
}
fn closure13() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        run_point_92(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method97(mut v0: Rc<UH3>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(_, v3) => {
                let mut v3: Rc<UH3> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method96(mut v0: Rc<UH7>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let mut v2: Rc<UH3> = v2;
                let mut v3: Rc<UH7> = v3;
                let s_v4: i32 = 0i32;
                let mut v5: i32 = method97(v2, s_v4);
                let s_v6: i32 = v1.wrapping_add(v5);
                (v0, v1) = (v3, s_v6);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn method98(mut v0: Rc<UH7>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(_, v3) => {
                let mut v3: Rc<UH7> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn span_95(mut v0: Rc<UH7>) -> i32 {
    let s_v1: i32 = 0i32;
    let mut v2: i32 = method98(v0.clone(), s_v1);
    let s_v3: i32 = v2.wrapping_sub(1i32);
    method96(v0, s_v3)
}
fn method100(mut v0: Rc<UH7>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(p, v3) => {
                let mut p: Rc<UH3> = p;
                let mut v3: Rc<UH7> = v3;
                let mut v4: bool = &*a_v1 == "";
                let mut s: Rc<str> = if v4 {
                    written_of_65(p)
                } else {
                    let mut b: Rc<str> = written_of_65(p);
                    let mut v8: Rc<str> = string_concat(&[&*a_v1, ".", &*b]);
                    v8
                };
                (v0, a_v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return a_v1;
            }
        }
    }
}
fn written_dotted_99(mut v0: Rc<UH7>) -> Rc<str> {
    let mut s: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method100(v0, s)
}
fn counted_94(mut v0: i32, mut v1: i32, mut v2: Rc<UH6>, mut v3: i32, mut ps: Rc<UH7>) -> (i32, i32, Rc<UH6>) {
    let mut v5: i32 = v0.wrapping_add(1i32);
    let mut v6: i32 = span_95(ps.clone());
    let mut v7: i32 = v1.wrapping_add(v6);
    let mut v8: Rc<str> = written_dotted_99(ps);
    let mut v9: Rc<UH6> = Rc::new(UH6::UH6_Cons(v3, v8, v2));
    (v5, v7, v9)
}
fn method102(mut v0: Rc<UH7>, mut v1: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let mut v2: Rc<UH3> = v2;
                let mut v3: Rc<UH7> = v3;
                let mut s: Rc<UH7> = Rc::new(UH7::UH7_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn dot_parts_101(mut v0: Rc<UH3>, mut v1: Rc<UH3>, mut acc_v2: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v8, cps) => {
                let mut v8: i32 = v8;
                let mut cps: Rc<UH3> = cps;
                let v10: bool = v8 == 46i32;
                if v10 {
                    let cur_v11: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                    let s_v12: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                    let mut v13: Rc<UH3> = method59(v1, s_v12);
                    let acc_v14: Rc<UH7> = Rc::new(UH7::UH7_Cons(v13, acc_v2));
                    (v0, v1, acc_v2) = (cps, cur_v11, acc_v14);
                    continue;
                } else {
                    let cur_v16: Rc<UH3> = Rc::new(UH3::UH3_Cons(v8, v1));
                    (v0, v1) = (cps, cur_v16);
                    continue;
                }
            }
            UH3::UH3_Nil => {
                let s_v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let mut v4: Rc<UH3> = method59(v1, s_v3);
                let mut v5: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let s_v6: Rc<UH7> = Rc::new(UH7::UH7_Cons(v4, v5));
                return method102(acc_v2, s_v6);
            }
        }
    }
}
fn nth_105(mut v0: i32, mut v1: Rc<UH7>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH7::UH7_Cons(v3, ps) => {
                let mut v3: Rc<UH3> = v3;
                let mut ps: Rc<UH7> = ps;
                let mut v5: bool = v0 <= 0i32;
                if v5 {
                    return v3;
                } else {
                    let mut i: i32 = v0.wrapping_sub(1i32);
                    (v0, v1) = (i, ps);
                    continue;
                }
            }
            UH7::UH7_Nil => {
                return { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
            }
        }
    }
}
fn method108(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v3, v4) => {
                let mut v3: i32 = v3;
                let mut v4: Rc<UH3> = v4;
                let mut s: bool = if v2 {
                    v0(v3)
                } else {
                    false
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v2;
            }
        }
    }
}
fn all_points_107(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>) -> bool {
    let mut s: bool = true;
    method108(v0, v1, s)
}
fn closure14() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        ascii_letter_62(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn tld_106(mut p: Rc<UH3>) -> bool {
    let mut s: i32 = 0i32;
    let mut n: i32 = method97(p.clone(), s);
    let mut v3: bool = n >= 2i32;
    let mut v5: bool = if v3 {
        let mut v4: bool = n <= 63i32;
        v4
    } else {
        false
    };
    if v5 {
        let mut f: Rc<dyn Fn(i32) -> bool> = closure14();
        all_points_107(f, p)
    } else {
        false
    }
}
fn wide_word_109(mut v0: i32) -> bool {
    let mut v1: bool = v0 >= 128i32;
    let mut v5: bool = if v1 {
        let mut v2: bool = v0 < 8192i32;
        if v2 {
            true
        } else {
            let mut v3: bool = v0 > 8303i32;
            v3
        }
    } else {
        false
    };
    if v5 {
        let mut v6: bool = v0 < 12288i32;
        if v6 {
            true
        } else {
            let mut v7: bool = v0 > 12351i32;
            v7
        }
    } else {
        false
    }
}
fn link_end_104(mut ps: Rc<UH7>, mut k: i32, mut v2: i32, mut c: i32) -> i32 {
    loop {
        let mut v4: bool = v2 < 2i32;
        if v4 {
            return 0i32;
        } else {
            let mut i: i32 = v2.wrapping_sub(1i32);
            let mut p: Rc<UH3> = nth_105(i, ps.clone());
            let mut v7: bool = tld_106(p);
            let mut v12: bool = if v7 {
                let mut v8: bool = v2 < k;
                if v8 {
                    true
                } else {
                    let mut v9: bool = wide_word_109(c);
                    let v10: bool = v9 == false;
                    v10
                }
            } else {
                false
            };
            if v12 {
                return v2;
            } else {
                v2 = i;
                continue;
            }
        }
    }
}
fn last_point_112(mut v0: Rc<UH3>, mut d: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, p) => {
                let mut v2: i32 = v2;
                let mut p: Rc<UH3> = p;
                match &*p {
                    UH3::UH3_Nil => {
                        return v2;
                    }
                    _ => {
                        v0 = p;
                        continue;
                    }
                }
            }
            UH3::UH3_Nil => {
                return d;
            }
        }
    }
}
fn inner_c15() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        let mut v1: bool = ascii_alnum_61(v0);
        let mut v3: bool = if v1 {
            true
        } else {
            let mut v2: bool = v0 == 45i32;
            v2
        };
        if v3 {
            true
        } else {
            let mut v4: bool = v0 == 95i32;
            v4
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn label_111(mut p: Rc<UH3>) -> bool {
    let c_v1: i32 = first_point_63(&p);
    let mut v2: bool = ascii_alnum_61(c_v1);
    let mut v6: bool = if v2 {
        let mut d: i32 = 0i32;
        let c_v4: i32 = last_point_112(p.clone(), d);
        ascii_alnum_61(c_v4)
    } else {
        false
    };
    if v6 {
        let mut f: Rc<dyn Fn(i32) -> bool> = inner_c15();
        all_points_107(f, p)
    } else {
        false
    }
}
fn leading_labels_110(mut v0: Rc<UH7>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(p, ps) => {
                let mut p: Rc<UH3> = p;
                let mut ps: Rc<UH7> = ps;
                let mut v4: bool = label_111(p);
                if v4 {
                    let mut n: i32 = v1.wrapping_add(1i32);
                    (v0, v1) = (ps, n);
                    continue;
                } else {
                    return v1;
                }
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn blocks_link_113(mut c: i32) -> bool {
    let mut v1: bool = wide_word_109(c);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c == 64i32;
        v2
    };
    if v3 {
        true
    } else {
        let mut v4: bool = c == 47i32;
        v4
    }
}
fn link_of_103(mut prev: i32, mut ps: Rc<UH7>, mut next: i32) -> i32 {
    let mut s: i32 = 0i32;
    let mut k: i32 = method98(ps.clone(), s);
    let mut n: i32 = 0i32;
    let mut l: i32 = leading_labels_110(ps.clone(), n);
    let mut v7: bool = blocks_link_113(prev);
    if v7 {
        0i32
    } else {
        let mut v8: i32 = l.wrapping_add(1i32);
        let mut v9: bool = v8 < k;
        let mut j: i32 = if v9 {
            v8
        } else {
            k
        };
        link_end_104(ps, k, j, next)
    }
}
fn taken_114(mut v0: i32, mut v1: Rc<UH7>) -> Rc<UH7> {
    match Rc::unwrap_or_clone(v1) {
        UH7::UH7_Cons(v2, ps) => {
            let mut v2: Rc<UH3> = v2;
            let mut ps: Rc<UH7> = ps;
            let mut v4: bool = v0 <= 0i32;
            if v4 {
                { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) }
            } else {
                let mut j: i32 = v0.wrapping_sub(1i32);
                let mut v7: Rc<UH7> = taken_114(j, ps);
                Rc::new(UH7::UH7_Cons(v2, v7))
            }
        }
        UH7::UH7_Nil => {
            { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) }
        }
    }
}
fn is_tld_117(mut backend: Rc<str>) -> bool {
    let mut b: Rc<str> = Rc::<str>::from(backend.to_lowercase());
    let mut key: Rc<str> = string_concat(&["|", &*b, "|"]);
    let s_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|aaa|aarp|abb|abbott|abbvie|abc|able|abogado|abudhabi|ac|academy|accenture|accountant|accountants|aco|actor|ad|ads|adult|ae|aeg|aero|aetna|af|afl|africa|ag|agakhan|agency|ai|aig|airbus|airforce|"); } LIT.with(|lit| lit.clone()) };
    let mut v5: bool = s_v4.contains(&*key);
    if v5 {
        true
    } else {
        let s_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|airtel|akdn|al|alibaba|alipay|allfinanz|allstate|ally|alsace|alstom|am|amazon|americanexpress|americanfamily|amex|amfam|amica|amsterdam|analytics|android|anquan|anz|ao|aol|apartments|app|apple|"); } LIT.with(|lit| lit.clone()) };
        let mut v7: bool = s_v6.contains(&*key);
        if v7 {
            true
        } else {
            let s_v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|aq|aquarelle|ar|arab|aramco|archi|army|arpa|art|arte|as|asda|asia|associates|at|athleta|attorney|au|auction|audi|audible|audio|auspost|author|auto|autos|aw|aws|ax|axa|az|azure|ba|baby|baidu|"); } LIT.with(|lit| lit.clone()) };
            let mut v9: bool = s_v8.contains(&*key);
            if v9 {
                true
            } else {
                let s_v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|banamex|band|bank|bar|barcelona|barclaycard|barclays|barefoot|bargains|baseball|basketball|bauhaus|bayern|bb|bbc|bbt|bbva|bcg|bcn|bd|be|beats|beauty|beer|berlin|best|bestbuy|bet|bf|bg|bh|bharti|bi|"); } LIT.with(|lit| lit.clone()) };
                let mut v11: bool = s_v10.contains(&*key);
                if v11 {
                    true
                } else {
                    let s_v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|bible|bid|bike|bing|bingo|bio|biz|bj|black|blackfriday|blockbuster|blog|bloomberg|blue|bm|bms|bmw|bn|bnpparibas|bo|boats|boehringer|bofa|bom|bond|boo|book|booking|bosch|bostik|boston|bot|boutique|"); } LIT.with(|lit| lit.clone()) };
                    let mut v13: bool = s_v12.contains(&*key);
                    if v13 {
                        true
                    } else {
                        let s_v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|box|br|bradesco|bridgestone|broadway|broker|brother|brussels|bs|bt|build|builders|business|buy|buzz|bv|bw|by|bz|bzh|ca|cab|cafe|cal|call|calvinklein|cam|camera|camp|canon|capetown|capital|"); } LIT.with(|lit| lit.clone()) };
                        let mut v15: bool = s_v14.contains(&*key);
                        if v15 {
                            true
                        } else {
                            let s_v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|capitalone|car|caravan|cards|care|career|careers|cars|casa|case|cash|casino|cat|catering|catholic|cba|cbn|cbre|cc|cd|center|ceo|cern|cf|cfa|cfd|cg|ch|chanel|channel|charity|chase|chat|cheap|"); } LIT.with(|lit| lit.clone()) };
                            let v17: bool = s_v16.contains(&*key);
                            if v17 {
                                true
                            } else {
                                let s_v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|chintai|christmas|chrome|church|ci|cipriani|circle|cisco|citadel|citi|citic|city|ck|cl|claims|cleaning|click|clinic|clinique|clothing|cloud|club|clubmed|cm|cn|co|coach|codes|coffee|college|"); } LIT.with(|lit| lit.clone()) };
                                let v19: bool = s_v18.contains(&*key);
                                if v19 {
                                    true
                                } else {
                                    let s_v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|cologne|com|commbank|community|company|compare|computer|comsec|condos|construction|consulting|contact|contractors|cooking|cool|coop|corsica|country|coupon|coupons|courses|cpa|cr|credit|"); } LIT.with(|lit| lit.clone()) };
                                    let v21: bool = s_v20.contains(&*key);
                                    if v21 {
                                        true
                                    } else {
                                        let s_v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|creditcard|creditunion|cricket|crown|crs|cruise|cruises|cu|cuisinella|cv|cw|cx|cy|cymru|cyou|cz|dad|dance|data|date|dating|datsun|day|dclk|dds|de|deal|dealer|deals|degree|delivery|dell|deloitte|"); } LIT.with(|lit| lit.clone()) };
                                        let v23: bool = s_v22.contains(&*key);
                                        if v23 {
                                            true
                                        } else {
                                            let s_v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|delta|democrat|dental|dentist|desi|design|dev|dhl|diamonds|diet|digital|direct|directory|discount|discover|dish|diy|dj|dk|dm|dnp|do|docs|doctor|dog|domains|dot|download|drive|dtv|dubai|dupont|"); } LIT.with(|lit| lit.clone()) };
                                            let v25: bool = s_v24.contains(&*key);
                                            if v25 {
                                                true
                                            } else {
                                                let s_v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|durban|dvag|dvr|dz|earth|eat|ec|eco|edeka|edu|education|ee|eg|email|emerck|energy|engineer|engineering|enterprises|epson|equipment|er|ericsson|erni|es|esq|estate|et|eu|eurovision|eus|events|"); } LIT.with(|lit| lit.clone()) };
                                                let mut v27: bool = s_v26.contains(&*key);
                                                if v27 {
                                                    true
                                                } else {
                                                    let s_v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|exchange|expert|exposed|express|extraspace|fage|fail|fairwinds|faith|family|fan|fans|farm|farmers|fashion|fast|fedex|feedback|ferrari|ferrero|fi|fidelity|fido|film|final|finance|financial|fire|"); } LIT.with(|lit| lit.clone()) };
                                                    let v29: bool = s_v28.contains(&*key);
                                                    if v29 {
                                                        true
                                                    } else {
                                                        let s_v30: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|firestone|firmdale|fish|fishing|fit|fitness|fj|fk|flickr|flights|flir|florist|flowers|fly|fm|fo|foo|food|football|ford|forex|forsale|forum|foundation|fox|fr|free|fresenius|frl|frogans|frontier|"); } LIT.with(|lit| lit.clone()) };
                                                        let v31: bool = s_v30.contains(&*key);
                                                        if v31 {
                                                            true
                                                        } else {
                                                            let s_v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|ftr|fujitsu|fun|fund|furniture|futbol|fyi|ga|gal|gallery|gallo|gallup|game|games|gap|garden|gay|gb|gbiz|gd|gdn|ge|gea|gent|genting|george|gf|gg|ggee|gh|gi|gift|gifts|gives|giving|gl|glass|gle|"); } LIT.with(|lit| lit.clone()) };
                                                            let v33: bool = s_v32.contains(&*key);
                                                            if v33 {
                                                                true
                                                            } else {
                                                                let s_v34: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|global|globo|gm|gmail|gmbh|gmo|gmx|gn|godaddy|gold|goldpoint|golf|goodyear|goog|google|gop|got|gov|gp|gq|gr|grainger|graphics|gratis|green|gripe|grocery|group|gs|gt|gu|gucci|guge|guide|guitars|guru|"); } LIT.with(|lit| lit.clone()) };
                                                                let v35: bool = s_v34.contains(&*key);
                                                                if v35 {
                                                                    true
                                                                } else {
                                                                    let s_v36: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|gw|gy|hair|hamburg|hangout|haus|hbo|hdfc|hdfcbank|health|healthcare|help|helsinki|here|hermes|hiphop|hisamitsu|hitachi|hiv|hk|hkt|hm|hn|hockey|holdings|holiday|homedepot|homegoods|homes|"); } LIT.with(|lit| lit.clone()) };
                                                                    let v37: bool = s_v36.contains(&*key);
                                                                    if v37 {
                                                                        true
                                                                    } else {
                                                                        let s_v38: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|homesense|honda|horse|hospital|host|hosting|hot|hotels|hotmail|house|how|hr|hsbc|ht|hu|hughes|hyatt|hyundai|ibm|icbc|ice|icu|id|ie|ieee|ifm|ikano|il|im|imamat|imdb|immo|immobilien|in|inc|"); } LIT.with(|lit| lit.clone()) };
                                                                        let v39: bool = s_v38.contains(&*key);
                                                                        if v39 {
                                                                            true
                                                                        } else {
                                                                            let s_v40: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|industries|infiniti|info|ing|ink|institute|insurance|insure|int|international|intuit|investments|io|ipiranga|iq|ir|irish|is|ismaili|ist|istanbul|it|itau|itv|jaguar|java|jcb|je|jeep|jetzt|jewelry|"); } LIT.with(|lit| lit.clone()) };
                                                                            let v41: bool = s_v40.contains(&*key);
                                                                            if v41 {
                                                                                true
                                                                            } else {
                                                                                let s_v42: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|jio|jll|jm|jmp|jnj|jo|jobs|joburg|jot|joy|jp|jpmorgan|jprs|juegos|kaufen|kddi|ke|kerryhotels|kerryproperties|kfh|kg|kh|ki|kia|kids|kim|kindle|kitchen|kiwi|km|kn|koeln|komatsu|kosher|kp|kpmg|"); } LIT.with(|lit| lit.clone()) };
                                                                                let v43: bool = s_v42.contains(&*key);
                                                                                if v43 {
                                                                                    true
                                                                                } else {
                                                                                    let s_v44: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|kpn|kr|krd|kred|kuokgroup|kw|ky|kyoto|kz|la|lacaixa|lamborghini|lamer|land|landrover|lanxess|lasalle|lat|latino|latrobe|law|lawyer|lb|lc|lds|lease|leclerc|lefrak|legal|lego|lexus|lgbt|li|lidl|"); } LIT.with(|lit| lit.clone()) };
                                                                                    let v45: bool = s_v44.contains(&*key);
                                                                                    if v45 {
                                                                                        true
                                                                                    } else {
                                                                                        let s_v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|life|lifeinsurance|lifestyle|lighting|like|lilly|limited|limo|lincoln|link|live|living|lk|llc|llp|loan|loans|locker|locus|lol|london|lotte|lotto|love|lpl|lplfinancial|lr|ls|lt|ltd|ltda|lu|lundbeck|"); } LIT.with(|lit| lit.clone()) };
                                                                                        let v47: bool = s_v46.contains(&*key);
                                                                                        if v47 {
                                                                                            true
                                                                                        } else {
                                                                                            let s_v48: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|luxe|luxury|lv|ly|ma|madrid|maif|maison|makeup|man|management|mango|map|market|marketing|markets|marriott|marshalls|mattel|mba|mc|mckinsey|md|me|med|media|meet|melbourne|meme|memorial|men|menu|"); } LIT.with(|lit| lit.clone()) };
                                                                                            let v49: bool = s_v48.contains(&*key);
                                                                                            if v49 {
                                                                                                true
                                                                                            } else {
                                                                                                let s_v50: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|merck|merckmsd|mg|mh|miami|microsoft|mil|mini|mint|mit|mitsubishi|mk|ml|mlb|mls|mm|mma|mn|mo|mobi|mobile|moda|moe|moi|mom|monash|money|monster|mormon|mortgage|moscow|moto|motorcycles|mov|movie|mp|"); } LIT.with(|lit| lit.clone()) };
                                                                                                let v51: bool = s_v50.contains(&*key);
                                                                                                if v51 {
                                                                                                    true
                                                                                                } else {
                                                                                                    let s_v52: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|mq|mr|ms|msd|mt|mtn|mtr|mu|museum|music|mv|mw|mx|my|mz|na|nab|nagoya|name|navy|nba|nc|ne|nec|net|netbank|netflix|network|neustar|new|news|next|nextdirect|nexus|nf|nfl|ng|ngo|nhk|ni|nico|nike|"); } LIT.with(|lit| lit.clone()) };
                                                                                                    let v53: bool = s_v52.contains(&*key);
                                                                                                    if v53 {
                                                                                                        true
                                                                                                    } else {
                                                                                                        let s_v54: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|nikon|ninja|nissan|nissay|nl|no|nokia|norton|now|nowruz|nowtv|np|nr|nra|nrw|ntt|nu|nyc|nz|obi|observer|office|okinawa|olayan|olayangroup|ollo|om|omega|one|ong|onl|online|ooo|open|oracle|orange|"); } LIT.with(|lit| lit.clone()) };
                                                                                                        let v55: bool = s_v54.contains(&*key);
                                                                                                        if v55 {
                                                                                                            true
                                                                                                        } else {
                                                                                                            let s_v56: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|org|organic|origins|osaka|otsuka|ott|ovh|pa|page|panasonic|paris|pars|partners|parts|party|pay|pccw|pe|pet|pf|pfizer|pg|ph|pharmacy|phd|philips|phone|photo|photography|photos|physio|pics|pictet|"); } LIT.with(|lit| lit.clone()) };
                                                                                                            let mut v57: bool = s_v56.contains(&*key);
                                                                                                            if v57 {
                                                                                                                true
                                                                                                            } else {
                                                                                                                let s_v58: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|pictures|pid|pin|ping|pink|pioneer|pizza|pk|pl|place|play|playstation|plumbing|plus|pm|pn|pnc|pohl|poker|politie|porn|post|pr|praxi|press|prime|pro|prod|productions|prof|progressive|promo|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                let v59: bool = s_v58.contains(&*key);
                                                                                                                if v59 {
                                                                                                                    true
                                                                                                                } else {
                                                                                                                    let s_v60: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|properties|property|protection|pru|prudential|ps|pt|pub|pw|pwc|py|qa|qpon|quebec|quest|racing|radio|re|read|realestate|realtor|realty|recipes|red|redumbrella|rehab|reise|reisen|reit|reliance|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                    let v61: bool = s_v60.contains(&*key);
                                                                                                                    if v61 {
                                                                                                                        true
                                                                                                                    } else {
                                                                                                                        let s_v62: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|ren|rent|rentals|repair|report|republican|rest|restaurant|review|reviews|rexroth|rich|richardli|ricoh|ril|rio|rip|ro|rocks|rodeo|rogers|room|rs|rsvp|ru|rugby|ruhr|run|rw|rwe|ryukyu|sa|saarland|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                        let v63: bool = s_v62.contains(&*key);
                                                                                                                        if v63 {
                                                                                                                            true
                                                                                                                        } else {
                                                                                                                            let s_v64: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|safe|safety|sakura|sale|salon|samsclub|samsung|sandvik|sandvikcoromant|sanofi|sap|sarl|sas|save|saxo|sb|sbi|sbs|sc|scb|schaeffler|schmidt|scholarships|school|schule|schwarz|science|scot|sd|se|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                            let v65: bool = s_v64.contains(&*key);
                                                                                                                            if v65 {
                                                                                                                                true
                                                                                                                            } else {
                                                                                                                                let s_v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|search|seat|secure|security|seek|select|sener|services|seven|sew|sex|sexy|sfr|sg|sh|shangrila|sharp|shell|shia|shiksha|shoes|shop|shopping|shouji|show|si|silk|sina|singles|site|sj|sk|ski|skin|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                let v67: bool = s_v66.contains(&*key);
                                                                                                                                if v67 {
                                                                                                                                    true
                                                                                                                                } else {
                                                                                                                                    let s_v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|sky|skype|sl|sling|sm|smart|smile|sn|sncf|so|soccer|social|softbank|software|sohu|solar|solutions|song|sony|soy|spa|space|sport|spot|sr|srl|ss|st|stada|staples|star|statebank|statefarm|stc|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                    let v69: bool = s_v68.contains(&*key);
                                                                                                                                    if v69 {
                                                                                                                                        true
                                                                                                                                    } else {
                                                                                                                                        let s_v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|stcgroup|stockholm|storage|store|stream|studio|study|style|su|sucks|supplies|supply|support|surf|surgery|suzuki|sv|swatch|swiss|sx|sy|sydney|systems|sz|tab|taipei|talk|taobao|target|tatamotors|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                        let v71: bool = s_v70.contains(&*key);
                                                                                                                                        if v71 {
                                                                                                                                            true
                                                                                                                                        } else {
                                                                                                                                            let s_v72: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|tatar|tattoo|tax|taxi|tc|tci|td|tdk|team|tech|technology|tel|temasek|tennis|teva|tf|tg|th|thd|theater|theatre|tiaa|tickets|tienda|tips|tires|tirol|tj|tjmaxx|tjx|tk|tkmaxx|tl|tm|tmall|tn|to|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                            let v73: bool = s_v72.contains(&*key);
                                                                                                                                            if v73 {
                                                                                                                                                true
                                                                                                                                            } else {
                                                                                                                                                let s_v74: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|today|tokyo|tools|top|toray|toshiba|total|tours|town|toyota|toys|tr|trade|trading|training|travel|travelers|travelersinsurance|trust|trv|tt|tube|tui|tunes|tushu|tv|tvs|tw|tz|ua|ubank|ubs|ug|uk|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                let v75: bool = s_v74.contains(&*key);
                                                                                                                                                if v75 {
                                                                                                                                                    true
                                                                                                                                                } else {
                                                                                                                                                    let s_v76: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|unicom|university|uno|uol|ups|us|uy|uz|va|vacations|vana|vanguard|vc|ve|vegas|ventures|verisign|versicherung|vet|vg|vi|viajes|video|vig|viking|villas|vin|vip|virgin|visa|vision|viva|vivo|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                    let v77: bool = s_v76.contains(&*key);
                                                                                                                                                    if v77 {
                                                                                                                                                        true
                                                                                                                                                    } else {
                                                                                                                                                        let s_v78: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|vlaanderen|vn|vodka|volvo|vote|voting|voto|voyage|vu|wales|walmart|walter|wang|wanggou|watch|watches|weather|weatherchannel|web|webcam|weber|website|wed|wedding|weibo|weir|wf|whoswho|wien|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                        let v79: bool = s_v78.contains(&*key);
                                                                                                                                                        if v79 {
                                                                                                                                                            true
                                                                                                                                                        } else {
                                                                                                                                                            let s_v80: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|wiki|williamhill|win|windows|wine|winners|wme|woodside|work|works|world|wow|ws|wtc|wtf|xbox|xerox|xihuan|xin|xxx|xyz|yachts|yahoo|yamaxun|yandex|ye|yodobashi|yoga|yokohama|you|youtube|yt|yun|za|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                            let v81: bool = s_v80.contains(&*key);
                                                                                                                                                            if v81 {
                                                                                                                                                                true
                                                                                                                                                            } else {
                                                                                                                                                                let s_v82: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|zappos|zara|zero|zip|zm|zone|zuerich|zw|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                                let v83: bool = s_v82.contains(&*key);
                                                                                                                                                                v83
                                                                                                                                                            }
                                                                                                                                                        }
                                                                                                                                                    }
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                }
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
fn method118(mut v0: Rc<str>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                let mut s: bool = if v2 {
                    true
                } else {
                    let mut v5: bool = &*v3 == &*v0;
                    v5
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn lower_121(mut v0: i32) -> i32 {
    let mut v1: bool = v0 >= 65i32;
    let mut v3: bool = if v1 {
        let mut v2: bool = v0 <= 90i32;
        v2
    } else {
        false
    };
    if v3 {
        let mut v4: i32 = v0.wrapping_add(32i32);
        v4
    } else {
        v0
    }
}
fn method120(mut v0: Rc<UH3>, mut a: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(c, v3) => {
                let mut c: i32 = c;
                let mut v3: Rc<UH3> = v3;
                let backend_v4: i32 = lower_121(c);
                let mut v5: bool = backend_v4 >= 0i32;
                let mut v7: bool = if v5 {
                    let mut v6: bool = backend_v4 <= 1114111i32;
                    v6
                } else {
                    false
                };
                let mut v11: bool = if v7 {
                    let mut v8: bool = backend_v4 < 55296i32;
                    if v8 {
                        true
                    } else {
                        let mut v9: bool = backend_v4 > 57343i32;
                        v9
                    }
                } else {
                    false
                };
                let mut b: Rc<str> = if v11 {
                    let mut v12: u32 = (backend_v4 as u32);
                    let mut v13: Option<char> = char::from_u32(v12);
                    let backend_v15: char = v13.unwrap();
                    let v16: Rc<str> = Rc::<str>::from(format!("{}", backend_v15));
                    v16
                } else {
                    let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v17
                };
                let mut s: Rc<str> = string_concat(&[&*a, &*b]);
                (v0, a) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return a;
            }
        }
    }
}
fn text_of_119(mut v0: Rc<UH3>) -> Rc<str> {
    let mut s: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method120(v0, s)
}
fn known_116(mut v0: US4, mut p: Rc<UH3>) -> bool {
    let mut t: Rc<str> = text_of_119(p);
    match v0 {
        US4::US4_Iana => {
            is_tld_117(t)
        }
        US4::US4_Listed(ts) => {
            let mut ts: Rc<UH0> = ts;
            let mut s: bool = false;
            method118(t, ts, s)
        }
    }
}
fn method123(mut v0: Rc<UH7>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(p, v3) => {
                let mut p: Rc<UH3> = p;
                let mut v3: Rc<UH7> = v3;
                let mut v4: bool = &*a_v1 == "";
                let mut s: Rc<str> = if v4 {
                    text_of_119(p)
                } else {
                    let mut b: Rc<str> = text_of_119(p);
                    let mut v8: Rc<str> = string_concat(&[&*a_v1, ".", &*b]);
                    v8
                };
                (v0, a_v1) = (v3, s);
                continue;
            }
            UH7::UH7_Nil => {
                return a_v1;
            }
        }
    }
}
fn dotted_122(mut v0: Rc<UH7>) -> Rc<str> {
    let mut s: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method123(v0, s)
}
fn accepted_115(mut set: US4, mut ps: Rc<UH7>, mut v2: i32) -> bool {
    let i_v3: i32 = v2.wrapping_sub(1i32);
    let mut last: Rc<UH3> = nth_105(i_v3, ps.clone());
    let mut v5: bool = known_116(set, last.clone());
    let mut v6: bool = v5 == false;
    if v6 {
        false
    } else {
        let mut v7: Rc<str> = dotted_122(ps.clone());
        let mut v8: bool = &*v7 == "t.co";
        if v8 {
            true
        } else {
            let mut s_v9: i32 = 0i32;
            let v10: i32 = method97(last, s_v9);
            let mut v11: bool = v10 != 2i32;
            if v11 {
                true
            } else {
                let i_v12: i32 = v2.wrapping_sub(2i32);
                let mut v13: Rc<UH3> = nth_105(i_v12, ps);
                let s_v14: i32 = 0i32;
                let mut v15: i32 = method97(v13, s_v14);
                let v16: bool = v15 > 2i32;
                v16
            }
        }
    }
}
fn link_count_93(mut tlds: US4, mut prev: i32, mut at: i32, mut cps: Rc<UH3>, mut next: i32, mut n_v5: i32, mut n_v6: i32, mut n_v7: Rc<UH6>) -> (i32, i32, Rc<UH6>) {
    let mut cur: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut acc: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
    let mut parts: Rc<UH7> = dot_parts_101(cps, cur, acc);
    let mut j: i32 = link_of_103(prev, parts.clone(), next);
    let mut v12: bool = j >= 2i32;
    let mut v15: bool = if v12 {
        let link_v13: Rc<UH7> = taken_114(j, parts.clone());
        accepted_115(tlds, link_v13, j)
    } else {
        false
    };
    let (mut v20, mut v21, mut v22): (i32, i32, Rc<UH6>) = if v15 {
        let link_v16: Rc<UH7> = taken_114(j, parts);
        let (mut v17, mut v18, mut v19): (i32, i32, Rc<UH6>) = counted_94(n_v5, n_v6, n_v7, at, link_v16);
        (v17, v18, v19)
    } else {
        (n_v5, n_v6, n_v7)
    };
    (v20, v21, v22)
}
fn through_run_91(mut tlds: US4, mut prev: i32, mut at: i32, mut cps: Rc<UH3>, mut n_v4: i32, mut n_v5: i32, mut n_v6: Rc<UH6>) -> (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) {
    let mut f: Rc<dyn Fn(i32) -> bool> = closure13();
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut s_v9, mut s_v10): (Rc<UH3>, Rc<UH3>) = run_while_58(f, cps, acc);
    let mut next: i32 = first_point_63(&s_v10);
    let (mut counts_v12, mut counts_v13, mut counts_v14): (i32, i32, Rc<UH6>) = link_count_93(tlds, prev, at, s_v9.clone(), next, n_v4, n_v5, n_v6);
    let s_v15: i32 = 0i32;
    let v16: i32 = method97(s_v9, s_v15);
    let v17: i32 = at.wrapping_add(v16);
    (46i32, v17, s_v10, counts_v12, counts_v13, counts_v14)
}
fn stepped_90(mut tlds: US4, mut c_v1: i32, mut c_v2: i32, mut c_v3: Rc<UH3>, mut c_v4: i32, mut c_v5: i32, mut c_v6: Rc<UH6>, mut c_v7: i32, mut v8: Rc<UH3>) -> (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) {
    let mut v9: bool = run_point_92(c_v7);
    let (mut v17, mut v18, mut v19, mut v20, mut v21, mut v22): (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) = if v9 {
        let (mut v10, mut v11, mut v12, mut v13, mut v14, mut v15): (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) = through_run_91(tlds, c_v1, c_v2, c_v3, c_v4, c_v5, c_v6);
        (v10, v11, v12, v13, v14, v15)
    } else {
        let v16: i32 = c_v2.wrapping_add(1i32);
        (c_v7, v16, v8, c_v4, c_v5, c_v6)
    };
    (v17, v18, v19, v20, v21, v22)
}
fn link_totals_of_89(mut tlds: US4, mut c_v1: i32, mut c_v2: i32, mut c_v3: Rc<UH3>, mut c_v4: i32, mut c_v5: i32, mut c_v6: Rc<UH6>) -> (i32, i32, Rc<UH6>) {
    loop {
        match &*c_v3 {
            UH3::UH3_Nil => {
                return (c_v4, c_v5, c_v6);
            }
            _ => {
                match &*c_v3 {
                    UH3::UH3_Cons(x, more) => {
                        let mut x: i32 = *x;
                        let mut more: Rc<UH3> = more.clone();
                        let (mut c_v9, mut c_v10, mut c_v11, mut c_v12, mut c_v13, mut c_v14): (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) = stepped_90(tlds.clone(), c_v1, c_v2, c_v3, c_v4, c_v5, c_v6, x, more);
                        (c_v1, c_v2, c_v3, c_v4, c_v5, c_v6) = (c_v9, c_v10, c_v11, c_v12, c_v13, c_v14);
                        continue;
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
fn links_in_88(mut tlds: US4, mut c_v1: Rc<UH3>) -> (i32, i32, Rc<UH6>) {
    let c_v2: i32 = -1i32;
    let c_v3: i32 = 0i32;
    let c_v4: i32 = 0i32;
    let c_v5: i32 = 0i32;
    let c_v6: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let (mut v7, mut v8, mut v9): (i32, i32, Rc<UH6>) = link_totals_of_89(tlds, c_v2, c_v3, c_v1, c_v4, c_v5, c_v6);
    (v7, v8, v9)
}
fn code_weight_125(mut v0: i32) -> i32 {
    let mut v1: bool = v0 <= 4351i32;
    let mut v5: bool = if v1 {
        true
    } else {
        let mut v2: bool = v0 >= 8192i32;
        if v2 {
            let mut v3: bool = v0 <= 8205i32;
            v3
        } else {
            false
        }
    };
    if v5 {
        1i32
    } else {
        let mut v6: bool = v0 >= 8208i32;
        let mut v8: bool = if v6 {
            let mut v7: bool = v0 <= 8223i32;
            v7
        } else {
            false
        };
        let mut v12: bool = if v8 {
            true
        } else {
            let mut v9: bool = v0 >= 8242i32;
            if v9 {
                let v10: bool = v0 <= 8247i32;
                v10
            } else {
                false
            }
        };
        if v12 {
            1i32
        } else {
            2i32
        }
    }
}
fn points_weight_124(mut v0: Rc<UH3>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(c, cs) => {
                let mut c: i32 = c;
                let mut cs: Rc<UH3> = cs;
                let mut v4: i32 = code_weight_125(c);
                let mut n: i32 = v1.wrapping_add(v4);
                (v0, v1) = (cs, n);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn link_weight_126() -> i32 {
    23i32
}
fn text_weight_87(mut tlds: US4, mut backend_v1: Rc<str>) -> i32 {
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v1).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let mut x: i32 = ((backend_v4) as i32);
    let mut i: i32 = 0i32;
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut cps: Rc<UH3> = method56(backend_v3, x, i, acc);
    let (mut n_v9, mut n_v10, mut n_v11): (i32, i32, Rc<UH6>) = links_in_88(tlds, cps.clone());
    let n_v12: i32 = 0i32;
    let mut v13: i32 = points_weight_124(cps, n_v12);
    let mut v14: i32 = v13.wrapping_sub(n_v10);
    let mut v15: i32 = link_weight_126();
    let v16: i32 = v15.wrapping_mul(n_v9);
    let v17: i32 = v14.wrapping_add(v16);
    v17
}
fn weight_of_85(mut tlds: US4, mut s: Rc<str>) -> i32 {
    let mut v2: i32 = text_weight_87(tlds, s);
    weight_value_86(v2)
}
fn method84(mut tlds: US4, mut v1: Rc<UH0>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(text, v4) => {
                let mut text: Rc<str> = text;
                let mut v4: Rc<UH0> = v4;
                let mut v5: i32 = weight_of_85(tlds.clone(), text.clone());
                let mut v6: bool = v5 > v2;
                let mut s: i32 = if v6 {
                    weight_of_85(tlds.clone(), text)
                } else {
                    v2
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn heaviest_83(mut v0: US4, mut v1: Rc<UH0>) -> i32 {
    let mut s: i32 = 0i32;
    method84(v0, v1, s)
}
fn flat_weight_128(mut tlds: US4, mut text: Rc<str>, mut texts: Rc<UH0>) -> i32 {
    let mut v3: i32 = weight_of_85(tlds.clone(), text);
    let mut v4: i32 = heaviest_83(tlds, texts);
    let mut v5: i32 = v3.wrapping_add(v4);
    v5
}
fn method133(mut v0: Rc<UH8>, mut v1: Rc<UH8>) -> Rc<UH8> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH8::UH8_Cons(v2, v3, v4) => {
                let mut v2: Rc<str> = v2;
                let mut v3: Rc<UH0> = v3;
                let mut v4: Rc<UH8> = v4;
                let mut s: Rc<UH8> = Rc::new(UH8::UH8_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH8::UH8_Nil => {
                return v1;
            }
        }
    }
}
fn done_tables_132(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>, mut v2: Rc<UH8>) -> (Rc<UH0>, Rc<UH8>) {
    let mut v3: Rc<UH0> = method33(v0, s_v1);
    let s_v4: Rc<UH8> = { thread_local!{ static CASE: Rc<UH8> = Rc::new(UH8::UH8_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH8> = method133(v2, s_v4);
    (v3, v5)
}
fn table_head_135(mut backend: Rc<str>) -> bool {
    let mut t: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("backend_switch"); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = t.starts_with(&*v2);
    let mut v6: bool = if v3 {
        let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
        let mut v5: bool = t.ends_with(&*v4);
        v5
    } else {
        false
    };
    if v6 {
        true
    } else {
        let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("run_target"); } LIT.with(|lit| lit.clone()) };
        let mut v8: bool = t.starts_with(&*search);
        if v8 {
            let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\|"); } LIT.with(|lit| lit.clone()) };
            let v10: bool = t.ends_with(&*v9);
            v10
        } else {
            false
        }
    }
}
fn table_split_134(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> US10 {
    loop {
        match &*v1 {
            UH0::UH0_Cons(l, lines) => {
                let mut l: Rc<str> = l.clone();
                let mut lines: Rc<UH0> = lines.clone();
                let mut v5: bool = table_head_135(l.clone());
                if v5 {
                    let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                    let mut v7: Rc<UH0> = method37(v0, s);
                    return US10::US10_Some(v7, v1);
                } else {
                    let mut before: Rc<UH0> = Rc::new(UH0::UH0_Cons(l, v0));
                    (v0, v1) = (before, lines);
                    continue;
                }
            }
            UH0::UH0_Nil => {
                return US10::US10_None;
            }
        }
    }
}
fn method142(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend, v3) => {
            let mut backend: Rc<str> = backend;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method142(v3, s);
            let mut v5: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v6: bool = &*v5 != "";
            if v6 {
                Rc::new(UH0::UH0_Cons(backend, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn non_blank_141(mut v0: Rc<UH0>) -> Rc<UH0> {
    let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method142(v0, s)
}
fn method145(mut v0: Rc<dyn Fn(Rc<str>) -> bool>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                let mut s: bool = if v2 {
                    v0(v3)
                } else {
                    false
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn all_of_144(mut v0: Rc<dyn Fn(Rc<str>) -> bool>, mut v1: Rc<UH0>) -> bool {
    let mut s: bool = true;
    method145(v0, v1, s)
}
fn method150(mut backend_v0: Rc<str>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(backend_v3, v4) => {
                let backend_v3: Rc<str> = backend_v3;
                let mut v4: Rc<UH0> = v4;
                let mut s: bool = if v2 {
                    true
                } else {
                    let mut v5: bool = backend_v0.contains(&*backend_v3);
                    v5
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn contains_any_149(mut v0: Rc<UH0>, mut v1: Rc<str>) -> bool {
    let mut s: bool = false;
    method150(v1, v0, s)
}
fn plain_call_148(mut backend: Rc<str>) -> bool {
    let mut v1: bool = &*backend != "";
    let mut v5: bool = if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v3: bool = backend.starts_with(&*v2);
        let mut v4: bool = v3 == false;
        v4
    } else {
        false
    };
    if v5 {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ? "); } LIT.with(|lit| lit.clone()) };
        let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?> "); } LIT.with(|lit| lit.clone()) };
        let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":= "); } LIT.with(|lit| lit.clone()) };
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\ "); } LIT.with(|lit| lit.clone()) };
        let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fun "); } LIT.with(|lit| lit.clone()) };
        let mut v12: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v13: Rc<UH0> = Rc::new(UH0::UH0_Cons(v11, v12));
        let mut v14: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v13));
        let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v9, v14));
        let v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v8, v15));
        let v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v16));
        let mut parts: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v17));
        let v19: bool = contains_any_149(parts, backend);
        let mut v20: bool = v19 == false;
        v20
    } else {
        false
    }
}
fn typed_open_151() -> Rc<str> {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" = (\\ () => "); } LIT.with(|lit| lit.clone()) };
    v0
}
fn method152(mut v0: Option<usize>) -> Option<usize> {
    v0
}
fn closure17() -> Rc<dyn Fn((usize)) -> i32> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((usize)) -> i32> = Rc::new(move |mut v0: (usize)| -> i32 {
        let mut v1: usize = (v0);
        let mut v2: i32 = ((v1) as i32);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method155(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v3, v4) => {
                let mut v3: i32 = v3;
                let mut v4: Rc<UH3> = v4;
                let mut s: bool = if v2 {
                    v0(v3)
                } else {
                    false
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v2;
            }
        }
    }
}
fn all_of_154(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>) -> bool {
    let mut s: bool = true;
    method155(v0, v1, s)
}
fn capital_word_153(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let mut x: i32 = ((backend_v3) as i32);
    let mut i: i32 = 0i32;
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x, i, acc);
    match Rc::unwrap_or_clone(v7) {
        UH3::UH3_Cons(v8, xs) => {
            let mut v8: i32 = v8;
            let mut xs: Rc<UH3> = xs;
            let v10: bool = v8 >= 65i32;
            let mut v12: bool = if v10 {
                let mut v11: bool = v8 <= 90i32;
                v11
            } else {
                false
            };
            if v12 {
                let mut f: Rc<dyn Fn(i32) -> bool> = closure14();
                all_of_154(f, xs)
            } else {
                false
            }
        }
        UH3::UH3_Nil => {
            false
        }
    }
}
fn closure18() -> Rc<dyn Fn((usize)) -> i32> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((usize)) -> i32> = Rc::new(move |mut v0: (usize)| -> i32 {
        let mut v1: usize = (v0);
        let mut v2: i32 = ((v1) as i32);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
fn typed_close_157(mut backend_v0: Rc<str>) -> i32 {
    let x_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(") : "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.rfind(&*x_v1);
    let x_v3: Option<usize> = method152(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure18();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let mut v7: i32 = v5.unwrap_or(-1i32);
    v7
}
fn typed_body_156(mut backend_v0: Rc<str>) -> Rc<str> {
    let backend_v1: Rc<str> = typed_open_151();
    let backend_v2: Option<usize> = backend_v0.find(&*backend_v1);
    let x_v3: Option<usize> = method152(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let mut v7: i32 = v5.unwrap_or(-1i32);
    let mut from: i32 = v7.wrapping_add(12i32);
    let mut v9: i32 = typed_close_157(backend_v0.clone());
    let v10: bool = v9 > from;
    if v10 {
        let mut v11: i32 = typed_close_157(backend_v0.clone());
        let backend_v12: i32 = v11.wrapping_sub(from);
        let x_v13: usize = ((from) as usize);
        let backend_v14: i32 = from.wrapping_add(backend_v12);
        let x_v15: usize = ((backend_v14) as usize);
        let v16: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v13..x_v15]);
        v16
    } else {
        let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v17
    }
}
fn typed_arm_147(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<str> = typed_open_151();
    let backend_v2: Option<usize> = backend_v0.find(&*backend_v1);
    let x_v3: Option<usize> = method152(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let at_v7: i32 = v5.unwrap_or(-1i32);
    let mut v8: bool = at_v7 > 0i32;
    let mut v13: bool = if v8 {
        let x_v9: usize = ((0i32) as usize);
        let x_v10: usize = ((at_v7) as usize);
        let mut w: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v9..x_v10]);
        capital_word_153(w)
    } else {
        false
    };
    let v16: bool = if v13 {
        let call_v14: Rc<str> = typed_body_156(backend_v0.clone());
        plain_call_148(call_v14)
    } else {
        false
    };
    if v16 {
        let v17: i32 = typed_close_157(backend_v0.clone());
        let at_v18: i32 = v17.wrapping_add(4i32);
        let call_v19: Rc<str> = tail_after_53(at_v18, backend_v0);
        plain_call_148(call_v19)
    } else {
        false
    }
}
fn bare_arm_158(mut backend_v0: Rc<str>) -> bool {
    let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" = \\ () => "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.find(&*search);
    let x_v3: Option<usize> = method152(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let at_v7: i32 = v5.unwrap_or(-1i32);
    let mut v8: bool = at_v7 > 0i32;
    let mut v13: bool = if v8 {
        let x_v9: usize = ((0i32) as usize);
        let x_v10: usize = ((at_v7) as usize);
        let mut w: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v9..x_v10]);
        capital_word_153(w)
    } else {
        false
    };
    if v13 {
        let at_v14: i32 = at_v7.wrapping_add(11i32);
        let mut call: Rc<str> = tail_after_53(at_v14, backend_v0);
        plain_call_148(call)
    } else {
        false
    }
}
fn switch_arm_146(mut backend: Rc<str>) -> bool {
    let mut arm: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: i32 = (backend.len() as i32);
    let mut v3: bool = v2 <= 120i32;
    if v3 {
        let mut v4: bool = bare_arm_158(arm.clone());
        if v4 {
            true
        } else {
            typed_arm_147(arm)
        }
    } else {
        false
    }
}
fn closure16() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        switch_arm_146(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn switch_head_143(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>, mut body: Rc<UH0>) -> bool {
    let search_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("backend_switch"); } LIT.with(|lit| lit.clone()) };
    let mut v4: bool = backend_v0.starts_with(&*search_v3);
    let mut v7: bool = if v4 {
        let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
        let mut v6: bool = backend_v0.ends_with(&*search_v5);
        v6
    } else {
        false
    };
    let v10: bool = if v7 {
        let mut v8: Rc<str> = Rc::<str>::from((backend_v1).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let mut v9: bool = &*v8 == "}";
        v9
    } else {
        false
    };
    let mut v13: bool = if v10 {
        let mut v11: bool = match &*body {
            UH0::UH0_Nil => {
                true
            }
            _ => {
                false
            }
        };
        let mut v12: bool = v11 != true;
        v12
    } else {
        false
    };
    if v13 {
        let mut f: Rc<dyn Fn(Rc<str>) -> bool> = closure16();
        all_of_144(f, body)
    } else {
        false
    }
}
fn method159(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend, v3) => {
            let mut backend: Rc<str> = backend;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method159(v3, s);
            let mut v5: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            Rc::new(UH0::UH0_Cons(v5, v4))
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn switch_shape_140(mut t: Rc<str>, mut lines: Rc<UH0>) -> US11 {
    let mut v2: Rc<UH0> = non_blank_141(lines);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = method37(v2, s_v3);
    match Rc::unwrap_or_clone(v4) {
        UH0::UH0_Cons(closing, v6) => {
            let mut closing: Rc<str> = closing;
            let mut v6: Rc<UH0> = v6;
            let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let mut arms: Rc<UH0> = method37(v6.clone(), s_v7);
            let mut v9: bool = switch_head_143(t.clone(), closing, arms);
            if v9 {
                let s_v10: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let mut v11: Rc<UH0> = method37(v6, s_v10);
                let s_v12: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let mut v13: Rc<UH0> = method159(v11, s_v12);
                US11::US11_Flat(t, v13)
            } else {
                US11::US11_NotFlat
            }
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn flat_switch_139(mut v0: &Rc<UH0>) -> US11 {
    match &**v0 {
        UH0::UH0_Cons(backend, rest) => {
            let mut backend: Rc<str> = backend.clone();
            let mut rest: Rc<UH0> = rest.clone();
            let mut t: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            switch_shape_140(t, rest)
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn run_target_head_162(mut backend: Rc<str>) -> bool {
    let search_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("run_target_args"); } LIT.with(|lit| lit.clone()) };
    let mut v2: bool = backend.starts_with(&*search_v1);
    let mut v5: bool = if v2 {
        true
    } else {
        let search_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("run_target "); } LIT.with(|lit| lit.clone()) };
        let mut v4: bool = backend.starts_with(&*search_v3);
        v4
    };
    if v5 {
        let search_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\|"); } LIT.with(|lit| lit.clone()) };
        let mut v7: bool = backend.ends_with(&*search_v6);
        v7
    } else {
        false
    }
}
fn target_call_164(mut backend_v0: Rc<str>) -> bool {
    let search_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" => "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.find(&*search_v1);
    let x_v3: Option<usize> = method152(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let mut b: i32 = v5.unwrap_or(-1i32);
    let mut v8: bool = b > 0i32;
    let mut v15: bool = if v8 {
        let x_v9: usize = ((0i32) as usize);
        let x_v10: usize = ((b) as usize);
        let backend_v11: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v9..x_v10]);
        let search_v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("="); } LIT.with(|lit| lit.clone()) };
        let mut v13: bool = backend_v11.contains(&*search_v12);
        let mut v14: bool = v13 == false;
        v14
    } else {
        false
    };
    if v15 {
        let at_v16: i32 = b.wrapping_add(4i32);
        let mut call: Rc<str> = tail_after_53(at_v16, backend_v0);
        plain_call_148(call)
    } else {
        false
    }
}
fn closure21() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        let mut v1: bool = word_char_60(v0);
        if v1 {
            true
        } else {
            let mut v2: bool = v0 == 39i32;
            v2
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn identifier_166(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let mut x: i32 = ((backend_v3) as i32);
    let mut i: i32 = 0i32;
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x, i, acc);
    match Rc::unwrap_or_clone(v7) {
        UH3::UH3_Cons(c, xs) => {
            let mut c: i32 = c;
            let mut xs: Rc<UH3> = xs;
            let v10: bool = ascii_letter_62(c);
            let mut v12: bool = if v10 {
                true
            } else {
                let mut v11: bool = c == 95i32;
                v11
            };
            if v12 {
                let mut f: Rc<dyn Fn(i32) -> bool> = closure21();
                all_of_154(f, xs)
            } else {
                false
            }
        }
        UH3::UH3_Nil => {
            false
        }
    }
}
fn closure20() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        identifier_166(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn arm_names_ok_165(mut backend_v0: Rc<str>, mut backend_v1: i32) -> bool {
    let mut v2: bool = backend_v1 > 0i32;
    if v2 {
        let mut f: Rc<dyn Fn(Rc<str>) -> bool> = closure20();
        let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let x_v5: usize = ((0i32) as usize);
        let x_v6: usize = ((backend_v1) as usize);
        let mut s: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v5..x_v6]);
        let mut xs: Rc<UH0> = split_list_36(separator, s);
        all_of_144(f, xs)
    } else {
        false
    }
}
fn run_target_arm_163(mut backend_v0: Rc<str>) -> bool {
    let mut arm: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let at_v2: i32 = 2i32;
    let mut rest: Rc<str> = tail_after_53(at_v2, arm.clone());
    let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" => \\ "); } LIT.with(|lit| lit.clone()) };
    let backend_v5: Option<usize> = rest.find(&*search);
    let mut x: Option<usize> = method152(backend_v5);
    let mut v7: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v8: Option<i32> = x.map(|x| v7(x));
    let mut a: i32 = v8.unwrap_or(-1i32);
    let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("| "); } LIT.with(|lit| lit.clone()) };
    let mut v12: bool = arm.starts_with(&*v11);
    let mut v14: bool = if v12 {
        arm_names_ok_165(rest.clone(), a)
    } else {
        false
    };
    let v17: bool = if v14 {
        let mut v15: i32 = (backend_v0.len() as i32);
        let v16: bool = v15 <= 120i32;
        v16
    } else {
        false
    };
    if v17 {
        let at_v18: i32 = a.wrapping_add(6i32);
        let mut params_call: Rc<str> = tail_after_53(at_v18, rest);
        target_call_164(params_call)
    } else {
        false
    }
}
fn closure19() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        run_target_arm_163(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn run_target_shape_161(mut t: Rc<str>, mut body: Rc<UH0>) -> US11 {
    let mut v2: bool = run_target_head_162(t.clone());
    let mut v5: bool = if v2 {
        let mut v3: bool = match &*body {
            UH0::UH0_Nil => {
                true
            }
            _ => {
                false
            }
        };
        let mut v4: bool = v3 != true;
        v4
    } else {
        false
    };
    let mut v8: bool = if v5 {
        let mut f: Rc<dyn Fn(Rc<str>) -> bool> = closure19();
        all_of_144(f, body.clone())
    } else {
        false
    };
    if v8 {
        let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v10: Rc<UH0> = method159(body, s);
        US11::US11_Flat(t, v10)
    } else {
        US11::US11_NotFlat
    }
}
fn flat_run_target_160(mut v0: &Rc<UH0>) -> US11 {
    match &**v0 {
        UH0::UH0_Cons(backend, lines) => {
            let mut backend: Rc<str> = backend.clone();
            let mut lines: Rc<UH0> = lines.clone();
            let mut t: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut arms: Rc<UH0> = non_blank_141(lines);
            run_target_shape_161(t, arms)
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn table_shape_138(mut backend_v0: Rc<str>, mut v1: Rc<UH0>) -> US11 {
    let backend_v2: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("backend_switch"); } LIT.with(|lit| lit.clone()) };
    let mut v4: bool = backend_v2.starts_with(&*v3);
    if v4 {
        let body_v5: Rc<UH0> = Rc::new(UH0::UH0_Cons(backend_v0, v1));
        flat_switch_139(&body_v5)
    } else {
        let body_v7: Rc<UH0> = Rc::new(UH0::UH0_Cons(backend_v0, v1));
        flat_run_target_160(&body_v7)
    }
}
fn shaped_step_167(mut v0: Rc<UH0>, mut v1: Rc<UH8>, mut v2: Rc<str>, mut v3: Rc<UH0>, mut v4: US11) -> (Rc<UH0>, Rc<UH8>) {
    match v4 {
        US11::US11_Flat(v5, v6) => {
            let mut v5: Rc<str> = v5;
            let mut v6: Rc<UH0> = v6;
            let mut v7: Rc<UH8> = Rc::new(UH8::UH8_Cons(v5, v6, v1));
            (v0, v7)
        }
        US11::US11_NotFlat => {
            let mut s: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3));
            let mut v9: Rc<UH0> = method33(v0, s);
            (v9, v1)
        }
    }
}
fn stepped_137(mut kept: Rc<UH0>, mut flats: Rc<UH8>, mut head: Rc<str>, mut rows: Rc<UH0>, mut v4: Rc<UH0>) -> (Rc<UH0>, Rc<UH8>, Rc<UH0>) {
    let mut shape: US11 = table_shape_138(head.clone(), rows.clone());
    let (mut v6, mut v7): (Rc<UH0>, Rc<UH8>) = shaped_step_167(kept, flats, head, rows, shape);
    (v6, v7, v4)
}
fn method169(mut v0: Rc<str>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let mut v3: bool = v2 >= v1;
        if v3 {
            return v1;
        } else {
            let mut v4: u8 = v0.clone().as_bytes()[v2 as usize];
            let mut v5: bool = v4 == b' ';
            if v5 {
                let mut i: i32 = v2.wrapping_add(1i32);
                v2 = i;
                continue;
            } else {
                return v2;
            }
        }
    }
}
fn indent_of_168(mut backend_v0: Rc<str>) -> i32 {
    let mut len: i32 = (backend_v0.clone().len() as i32);
    let mut i: i32 = 0i32;
    let backend_v3: i32 = method169(backend_v0.clone(), len, i);
    let backend_v4: i32 = len.wrapping_sub(1i32);
    let mut v5: Rc<str> = string_slice(&backend_v0, backend_v3 as i64, backend_v4 as i64);
    let mut v6: i32 = (v5.len() as i32);
    let mut v7: i32 = len.wrapping_sub(v6);
    v7
}
fn closes_table_172(mut v0: i32, mut backend: Rc<str>) -> bool {
    let mut v2: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v3: bool = &*v2 == "}";
    if v3 {
        let mut v4: i32 = indent_of_168(backend);
        let mut v5: bool = v4 == v0;
        v5
    } else {
        false
    }
}
fn table_stop_171(mut depth: i32, mut v1: Rc<UH0>, mut l: Rc<str>, mut v3: Rc<UH0>) -> (Rc<UH0>, Rc<UH0>) {
    let mut v4: bool = closes_table_172(depth, l.clone());
    if v4 {
        let mut v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let s_v6: Rc<UH0> = Rc::new(UH0::UH0_Cons(l, v5));
        let mut v7: Rc<UH0> = method37(v1, s_v6);
        (v7, v3)
    } else {
        let s_v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v9: Rc<UH0> = method37(v1, s_v8);
        let v10: Rc<UH0> = Rc::new(UH0::UH0_Cons(l, v3));
        (v9, v10)
    }
}
fn inside_table_173(mut v0: i32, mut backend: Rc<str>) -> bool {
    let mut v2: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v3: bool = &*v2 == "";
    if v3 {
        true
    } else {
        let mut v4: i32 = indent_of_168(backend);
        let mut v5: bool = v4 > v0;
        v5
    }
}
fn table_end_170(mut depth: i32, mut taken_v1: Rc<UH0>, mut v2: Rc<UH0>) -> (Rc<UH0>, Rc<UH0>) {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH0::UH0_Cons(l, lines) => {
                let mut l: Rc<str> = l;
                let mut lines: Rc<UH0> = lines;
                let mut v8: bool = inside_table_173(depth, l.clone());
                if v8 {
                    let taken_v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(l, taken_v1));
                    (taken_v1, v2) = (taken_v9, lines);
                    continue;
                } else {
                    return table_stop_171(depth, taken_v1, l, lines);
                }
            }
            UH0::UH0_Nil => {
                let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let mut v4: Rc<UH0> = method37(taken_v1, s);
                let mut v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                return (v4, v5);
            }
        }
    }
}
fn table_next_136(mut v0: Rc<UH0>, mut flats: Rc<UH8>, mut s: Rc<UH0>, mut l: Rc<str>, mut lines: Rc<UH0>) -> (Rc<UH0>, Rc<UH8>, Rc<UH0>) {
    let mut depth: i32 = indent_of_168(l.clone());
    let mut taken: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let (mut rows, mut rest): (Rc<UH0>, Rc<UH0>) = table_end_170(depth, taken, lines);
    let mut kept: Rc<UH0> = method33(v0, s);
    stepped_137(kept, flats, l, rows, rest)
}
fn split_tables_131(mut lines: Rc<UH0>, mut frame: Rc<UH0>, mut flats: Rc<UH8>) -> (Rc<UH0>, Rc<UH8>) {
    loop {
        let mut before: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v4: US10 = table_split_134(before, lines.clone());
        match v4 {
            US10::US10_Some(prefix, v6) => {
                let mut prefix: Rc<UH0> = prefix;
                let mut v6: Rc<UH0> = v6;
                match Rc::unwrap_or_clone(v6) {
                    UH0::UH0_Cons(head, after) => {
                        let mut head: Rc<str> = head;
                        let mut after: Rc<UH0> = after;
                        let (mut fr, mut fl, mut ls): (Rc<UH0>, Rc<UH8>, Rc<UH0>) = table_next_136(frame, flats, prefix, head, after);
                        (lines, frame, flats) = (ls, fr, fl);
                        continue;
                    }
                    _ => {
                        return done_tables_132(frame, lines, flats);
                    }
                }
            }
            _ => {
                return done_tables_132(frame, lines, flats);
            }
        }
    }
}
fn joined_lines_174(mut v0: Rc<UH0>) -> Rc<str> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(a_v2, ls) => {
            let a_v2: Rc<str> = a_v2;
            let mut ls: Rc<UH0> = ls;
            match &*ls {
                UH0::UH0_Nil => {
                    a_v2
                }
                _ => {
                    let mut b: Rc<str> = joined_lines_174(ls);
                    let mut v6: Rc<str> = string_concat(&[&*a_v2, "\n", &*b]);
                    v6
                }
            }
        }
        UH0::UH0_Nil => {
            let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            v1
        }
    }
}
fn flat_part_176(mut tlds: US4, mut v1: i32, mut text: Rc<str>, mut texts: Rc<UH0>) -> i32 {
    let mut v4: i32 = weight_of_85(tlds.clone(), text);
    let mut v5: i32 = v1.wrapping_add(v4);
    let mut v6: i32 = heaviest_83(tlds, texts);
    let mut v7: i32 = v5.wrapping_add(v6);
    v7
}
fn method175(mut v0: US4, mut v1: Rc<UH8>, mut n: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH8::UH8_Cons(p_v3, p_v4, v5) => {
                let p_v3: Rc<str> = p_v3;
                let p_v4: Rc<UH0> = p_v4;
                let mut v5: Rc<UH8> = v5;
                let mut s: i32 = flat_part_176(v0.clone(), n, p_v3, p_v4);
                (v1, n) = (v5, s);
                continue;
            }
            UH8::UH8_Nil => {
                return n;
            }
        }
    }
}
fn framed_130(mut tlds: US4, mut ls_v1: Rc<UH0>, mut text_v2: Rc<str>) -> i32 {
    let mut fr: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut fl: Rc<UH8> = { thread_local!{ static CASE: Rc<UH8> = Rc::new(UH8::UH8_Nil); } CASE.with(|case| case.clone()) };
    let (mut ls_v5, mut v6): (Rc<UH0>, Rc<UH8>) = split_tables_131(ls_v1, fr, fl);
    match &*v6 {
        UH8::UH8_Nil => {
            weight_of_85(tlds, text_v2)
        }
        _ => {
            let text_v8: Rc<str> = joined_lines_174(ls_v5);
            let mut v9: i32 = weight_of_85(tlds.clone(), text_v8);
            let mut s: i32 = 0i32;
            let mut v11: i32 = method175(tlds, v6, s);
            let mut v12: i32 = v9.wrapping_add(v11);
            v12
        }
    }
}
fn digit_or_suffix_180(mut v0: i32) -> bool {
    let mut v1: bool = v0 >= 48i32;
    let mut v3: bool = if v1 {
        let mut v2: bool = v0 <= 57i32;
        v2
    } else {
        false
    };
    if v3 {
        true
    } else {
        let mut v4: bool = v0 == 105i32;
        v4
    }
}
fn closure22() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        digit_or_suffix_180(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn result_literal_179(mut backend_v0: Rc<str>) -> bool {
    let mut v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: bool = &*v1 != "";
    if v2 {
        let mut f: Rc<dyn Fn(i32) -> bool> = closure22();
        let backend_v4: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let backend_v5: Rc<Vec<char>> = Rc::new((&*backend_v4).chars().collect());
        let backend_v6: Rc<Vec<char>> = Rc::new((backend_v5).as_ref().iter().rev().cloned().collect::<Vec<_>>());
        let backend_v7: usize = (backend_v6).len();
        let mut x: i32 = ((backend_v7) as i32);
        let mut i: i32 = 0i32;
        let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let mut xs: Rc<UH3> = method56(backend_v6, x, i, acc);
        all_of_154(f, xs)
    } else {
        false
    }
}
fn export_rows_178(mut v0: Rc<UH0>) -> Rc<UH0> {
    let s_v1: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v2: Rc<UH0> = method37(v0.clone(), s_v1);
    match Rc::unwrap_or_clone(v2) {
        UH0::UH0_Cons(raw, v4) => {
            let mut raw: Rc<str> = raw;
            let mut v4: Rc<UH0> = v4;
            let mut v5: bool = result_literal_179(raw);
            if v5 {
                let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                method37(v4, s_v6)
            } else {
                v0
            }
        }
        UH0::UH0_Nil => {
            { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) }
        }
    }
}
fn control_logic_182() -> Rc<UH0> {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ? "); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?> "); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":= "); } LIT.with(|lit| lit.clone()) };
    let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fun "); } LIT.with(|lit| lit.clone()) };
    let mut v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v6: Rc<UH0> = Rc::new(UH0::UH0_Cons(v4, v5));
    let mut v7: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v6));
    let mut v8: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v7));
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v1, v8));
    Rc::new(UH0::UH0_Cons(v0, v9))
}
fn export_row_181(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("export \""); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = backend_v1.starts_with(&*v2);
    if v3 {
        let mut parts: Rc<UH0> = control_logic_182();
        let mut v5: bool = contains_any_149(parts, backend_v0);
        let mut v6: bool = v5 == false;
        v6
    } else {
        false
    }
}
fn closure23() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        export_row_181(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn flat_exports_177(mut lines: Rc<UH0>) -> US11 {
    let mut kept: Rc<UH0> = non_blank_141(lines);
    let mut rows: Rc<UH0> = export_rows_178(kept);
    let mut v3: bool = match &*rows {
        UH0::UH0_Nil => {
            true
        }
        _ => {
            false
        }
    };
    let mut v4: bool = v3 != true;
    let mut v7: bool = if v4 {
        let mut f: Rc<dyn Fn(Rc<str>) -> bool> = closure23();
        all_of_144(f, rows.clone())
    } else {
        false
    };
    if v7 {
        let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v9: Rc<UH0> = method159(rows, s);
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        US11::US11_Flat(v10, v9)
    } else {
        US11::US11_NotFlat
    }
}
fn exports_or_framed_129(mut tlds: US4, mut body: Rc<UH0>, mut text: Rc<str>) -> i32 {
    let mut v3: US11 = flat_exports_177(body.clone());
    match v3 {
        US11::US11_Flat(_, _) => {
            0i32
        }
        US11::US11_NotFlat => {
            framed_130(tlds, body, text)
        }
    }
}
fn dispatch_arm_186(mut backend: Rc<str>) -> bool {
    let mut arm: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("| "); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = arm.starts_with(&*v2);
    let mut v6: bool = if v3 {
        let mut v4: i32 = (backend.len() as i32);
        let mut v5: bool = v4 <= 120i32;
        v5
    } else {
        false
    };
    if v6 {
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
        let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ? "); } LIT.with(|lit| lit.clone()) };
        let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?> "); } LIT.with(|lit| lit.clone()) };
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":= "); } LIT.with(|lit| lit.clone()) };
        let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\ "); } LIT.with(|lit| lit.clone()) };
        let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fun "); } LIT.with(|lit| lit.clone()) };
        let mut v13: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v14: Rc<UH0> = Rc::new(UH0::UH0_Cons(v12, v13));
        let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v11, v14));
        let v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v15));
        let v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v9, v16));
        let v18: Rc<UH0> = Rc::new(UH0::UH0_Cons(v8, v17));
        let mut parts: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v18));
        let mut v20: bool = contains_any_149(parts, arm);
        let v21: bool = v20 == false;
        v21
    } else {
        false
    }
}
fn closure24() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        dispatch_arm_186(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn dispatch_head_185(mut backend: Rc<str>, mut body: Rc<UH0>) -> bool {
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = backend.starts_with(&*v2);
    let mut v6: bool = if v3 {
        let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?|"); } LIT.with(|lit| lit.clone()) };
        let mut v5: bool = backend.ends_with(&*search);
        v5
    } else {
        false
    };
    let mut v9: bool = if v6 {
        let mut v7: bool = match &*body {
            UH0::UH0_Nil => {
                true
            }
            _ => {
                false
            }
        };
        let mut v8: bool = v7 != true;
        v8
    } else {
        false
    };
    if v9 {
        let mut f: Rc<dyn Fn(Rc<str>) -> bool> = closure24();
        all_of_144(f, body)
    } else {
        false
    }
}
fn dispatch_shape_184(mut t: Rc<str>, mut kept: Rc<UH0>) -> US11 {
    let mut v2: bool = dispatch_head_185(t.clone(), kept.clone());
    if v2 {
        let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v4: Rc<UH0> = method159(kept, s);
        US11::US11_Flat(t, v4)
    } else {
        US11::US11_NotFlat
    }
}
fn flat_dispatch_183(mut v0: &Rc<UH0>) -> US11 {
    match &**v0 {
        UH0::UH0_Cons(backend, lines) => {
            let mut backend: Rc<str> = backend.clone();
            let mut lines: Rc<UH0> = lines.clone();
            let mut t: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut kept: Rc<UH0> = non_blank_141(lines);
            dispatch_shape_184(t, kept)
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn first_flat_187(mut v0: US11, mut v1: US11, mut v2: US11) -> US11 {
    match &v0 {
        US11::US11_Flat(_, _) => {
            v0
        }
        US11::US11_NotFlat => {
            match &v1 {
                US11::US11_Flat(_, _) => {
                    v1
                }
                US11::US11_NotFlat => {
                    v2
                }
            }
        }
    }
}
fn shaped_weight_127(mut tlds: US4, mut body: Rc<UH0>, mut text: Rc<str>) -> i32 {
    let mut a: US11 = flat_dispatch_183(&body);
    let mut b: US11 = flat_switch_139(&body);
    let mut c: US11 = flat_run_target_160(&body);
    let mut v6: US11 = first_flat_187(a, b, c);
    match v6 {
        US11::US11_Flat(h, arms) => {
            let mut h: Rc<str> = h;
            let mut arms: Rc<UH0> = arms;
            flat_weight_128(tlds, h, arms)
        }
        US11::US11_NotFlat => {
            exports_or_framed_129(tlds, body, text)
        }
    }
}
enum Group194 {
    M194(Rc<UH3>, Rc<UH3>),
    M195(Rc<UH3>, Rc<UH3>),
}
fn group_194(mut st: Group194) -> US12 {
    loop {
        match st {
            Group194::M194(mut v0, mut v1) => {
                match Rc::unwrap_or_clone(v0) {
                    UH3::UH3_Cons(v3, cps) => {
                        let mut v3: i32 = v3;
                        let mut cps: Rc<UH3> = cps;
                        let mut v5: bool = v3 == 34i32;
                        if v5 {
                            let mut v6: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                            let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v6));
                            let mut v8: Rc<UH3> = method59(v1, s);
                            return US12::US12_Some(v8, cps);
                        } else {
                            let v10: bool = v3 == 92i32;
                            if v10 {
                                let acc_v11: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v1));
                                st = Group194::M195(cps, acc_v11);
                                continue;
                            } else {
                                let acc_v13: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v1));
                                st = Group194::M194(cps, acc_v13);
                                continue;
                            }
                        }
                    }
                    UH3::UH3_Nil => {
                        return US12::US12_None;
                    }
                }
            }
            Group194::M195(mut v0, mut v1) => {
                match Rc::unwrap_or_clone(v0) {
                    UH3::UH3_Cons(v3, cps) => {
                        let mut v3: i32 = v3;
                        let mut cps: Rc<UH3> = cps;
                        let mut acc: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v1));
                        st = Group194::M194(cps, acc);
                        continue;
                    }
                    UH3::UH3_Nil => {
                        return US12::US12_None;
                    }
                }
            }
        }
    }
}
fn escaped_body_195(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> US12 {
    group_194(Group194::M195(v0, v1))
}
fn quoted_body_194(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> US12 {
    group_194(Group194::M194(v0, v1))
}
fn quoted_at_193(mut v0: i32, mut cps: Rc<UH3>) -> US12 {
    let mut v2: bool = v0 == 34i32;
    if v2 {
        let mut v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let mut acc: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, v3));
        quoted_body_194(cps, acc)
    } else {
        US12::US12_None
    }
}
fn method197(mut v0: Rc<UH3>, mut s: Rc<UH3>) -> Rc<UH3> {
    match Rc::unwrap_or_clone(v0) {
        UH3::UH3_Cons(v2, v3) => {
            let mut v2: i32 = v2;
            let mut v3: Rc<UH3> = v3;
            let mut v4: Rc<UH3> = method197(v3, s);
            Rc::new(UH3::UH3_Cons(v2, v4))
        }
        UH3::UH3_Nil => {
            s
        }
    }
}
fn kept_piece_196(mut v0: Rc<UH3>, mut v1: Rc<UH3>, mut v2: &Rc<UH3>, mut s_v3: Rc<UH3>, mut v4: Rc<UH7>) -> (Rc<UH3>, Rc<UH7>) {
    let s_v5: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v6: Rc<UH3> = method59(v0, s_v5);
    let mut v7: Rc<UH3> = method197(v6, s_v3);
    let mut v8: Rc<UH7> = Rc::new(UH7::UH7_Cons(v1, v4));
    (v7, v8)
}
fn kept_point_198(mut v0: i32, mut v1: Rc<UH3>, mut v2: Rc<UH7>) -> (Rc<UH3>, Rc<UH7>) {
    let mut v3: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, v1));
    (v3, v2)
}
fn split_literals_192(mut fill: Rc<UH3>, mut v1: Rc<UH3>, mut s_v2: Rc<UH3>, mut s_v3: Rc<UH7>) -> (Rc<UH3>, Rc<UH7>) {
    loop {
        match &*v1 {
            UH3::UH3_Nil => {
                return (s_v2, s_v3);
            }
            _ => {
                match Rc::unwrap_or_clone(v1) {
                    UH3::UH3_Cons(c, rest) => {
                        let mut c: i32 = c;
                        let mut rest: Rc<UH3> = rest;
                        let mut v6: US12 = quoted_at_193(c, rest.clone());
                        match &v6 {
                            US12::US12_Some(q_v7, q_v8) => {
                                let q_v7: Rc<UH3> = q_v7.clone();
                                let q_v8: Rc<UH3> = q_v8.clone();
                                let (mut s_v9, mut s_v10): (Rc<UH3>, Rc<UH7>) = kept_piece_196(fill.clone(), q_v7, &q_v8, s_v2, s_v3);
                                (v1, s_v2, s_v3) = (q_v8, s_v9, s_v10);
                                continue;
                            }
                            _ => {
                                match v6 {
                                    US12::US12_None => {
                                        let (mut s_v13, mut s_v14): (Rc<UH3>, Rc<UH7>) = kept_point_198(c, s_v2, s_v3);
                                        (v1, s_v2, s_v3) = (rest, s_v13, s_v14);
                                        continue;
                                    }
                                    _ => unreachable!(),
                                }
                            }
                        }
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
fn literal_split_of_191(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> (Rc<UH3>, Rc<UH7>) {
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let x_v5: i32 = ((backend_v4) as i32);
    let i_v6: i32 = 0i32;
    let acc_v7: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut fill: Rc<UH3> = method56(backend_v3, x_v5, i_v6, acc_v7);
    let mut backend_v9: Rc<Vec<char>> = Rc::new((&*backend_v1).chars().collect());
    let backend_v10: Rc<Vec<char>> = Rc::new((backend_v9).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v11: usize = (backend_v10).len();
    let x_v12: i32 = ((backend_v11) as i32);
    let i_v13: i32 = 0i32;
    let acc_v14: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut cps: Rc<UH3> = method56(backend_v10, x_v12, i_v13, acc_v14);
    let s_v16: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let s_v17: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
    let (mut v18, mut v19): (Rc<UH3>, Rc<UH7>) = split_literals_192(fill, cps, s_v16, s_v17);
    (v18, v19)
}
fn without_literals_190(mut fill: Rc<str>, mut text: Rc<str>) -> Rc<str> {
    let (mut v2, mut v3): (Rc<UH3>, Rc<UH7>) = literal_split_of_191(fill, text);
    let mut s: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut p: Rc<UH3> = method59(v2, s);
    written_of_65(p)
}
fn prefix_rest_203(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> US13 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v14, name) => {
                let mut v14: i32 = v14;
                let mut name: Rc<UH3> = name;
                match Rc::unwrap_or_clone(v1) {
                    UH3::UH3_Cons(v16, cps) => {
                        let v16: i32 = v16;
                        let mut cps: Rc<UH3> = cps;
                        let v18: bool = v14 == v16;
                        if v18 {
                            (v0, v1) = (name, cps);
                            continue;
                        } else {
                            return US13::US13_None;
                        }
                    }
                    _ => {
                        return US13::US13_None;
                    }
                }
            }
            UH3::UH3_Nil => {
                match &*v1 {
                    UH3::UH3_Cons(v2, _) => {
                        let mut v2: i32 = *v2;
                        let mut v4: bool = v2 == 32i32;
                        let mut v6: bool = if v4 {
                            true
                        } else {
                            let mut v5: bool = v2 == 9i32;
                            v5
                        };
                        let mut v8: bool = if v6 {
                            true
                        } else {
                            let mut v7: bool = v2 == 40i32;
                            v7
                        };
                        if v8 {
                            return US13::US13_Some(v1);
                        } else {
                            return US13::US13_None;
                        }
                    }
                    _ => {
                        return US13::US13_None;
                    }
                }
            }
        }
    }
}
fn name_at_202(mut name: Rc<UH3>, mut c: i32, mut cps: Rc<UH3>) -> US13 {
    let mut v3: bool = word_char_60(c);
    let mut v5: bool = if v3 {
        true
    } else {
        let mut v4: bool = c == 46i32;
        v4
    };
    let mut v7: bool = if v5 {
        true
    } else {
        let mut v6: bool = c == 39i32;
        v6
    };
    let mut guarded: bool = if v7 {
        true
    } else {
        let mut v8: bool = c == 34i32;
        v8
    };
    if guarded {
        US13::US13_None
    } else {
        prefix_rest_203(name, cps)
    }
}
fn strip_name_201(mut name: Rc<UH3>, mut prev_v1: i32, mut cps_v2: Rc<UH3>, mut acc_v3: Rc<UH3>) -> Rc<UH3> {
    loop {
        match &*cps_v2 {
            UH3::UH3_Cons(prev_v6, cps_v7) => {
                let prev_v6: i32 = *prev_v6;
                let cps_v7: Rc<UH3> = cps_v7.clone();
                let mut v8: US13 = name_at_202(name.clone(), prev_v1, cps_v2);
                match v8 {
                    US13::US13_None => {
                        let acc_v12: Rc<UH3> = Rc::new(UH3::UH3_Cons(prev_v6, acc_v3));
                        (prev_v1, cps_v2, acc_v3) = (prev_v6, cps_v7, acc_v12);
                        continue;
                    }
                    US13::US13_Some(after) => {
                        let mut after: Rc<UH3> = after;
                        let prev_v10: i32 = 32i32;
                        (prev_v1, cps_v2) = (prev_v10, after);
                        continue;
                    }
                }
            }
            UH3::UH3_Nil => {
                let mut s: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                return method59(acc_v3, s);
            }
        }
    }
}
fn without_name_200(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> Rc<str> {
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v1).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let x_v5: i32 = ((backend_v4) as i32);
    let i_v6: i32 = 0i32;
    let acc_v7: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut name: Rc<UH3> = method56(backend_v3, x_v5, i_v6, acc_v7);
    let mut prev: i32 = -1i32;
    let backend_v10: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v11: Rc<Vec<char>> = Rc::new((backend_v10).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v12: usize = (backend_v11).len();
    let x_v13: i32 = ((backend_v12) as i32);
    let i_v14: i32 = 0i32;
    let acc_v15: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut cps: Rc<UH3> = method56(backend_v11, x_v13, i_v14, acc_v15);
    let acc_v17: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut p: Rc<UH3> = strip_name_201(name, prev, cps, acc_v17);
    written_of_65(p)
}
fn method199(mut v0: Rc<UH0>, mut text: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(name, v3) => {
                let mut name: Rc<str> = name;
                let mut v3: Rc<UH0> = v3;
                let mut s: Rc<str> = without_name_200(text, name);
                (v0, text) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return text;
            }
        }
    }
}
fn literal_bare_189(mut v0: Rc<UH0>, mut text: Rc<str>) -> Rc<str> {
    let mut fill: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\"\""); } LIT.with(|lit| lit.clone()) };
    let backend_v3: Rc<str> = without_literals_190(fill, text);
    let mut s: Rc<str> = Rc::<str>::from((backend_v3).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v5: Rc<str> = method199(v0, s);
    let mut v6: Rc<str> = Rc::<str>::from((backend_v5).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    v6
}
fn method205(mut backend_v0: Rc<str>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(backend_v3, v4) => {
                let backend_v3: Rc<str> = backend_v3;
                let mut v4: Rc<UH0> = v4;
                let mut s: bool = if v2 {
                    true
                } else {
                    let mut v5: bool = backend_v0.starts_with(&*backend_v3);
                    v5
                };
                (v1, v2) = (v4, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn starts_with_any_204(mut v0: Rc<UH0>, mut v1: Rc<str>) -> bool {
    let mut s: bool = false;
    method205(v1, v0, s)
}
fn name_start_207(mut c: i32, mut v1: i32) -> bool {
    let mut v2: bool = v1 >= 97i32;
    let mut v4: bool = if v2 {
        let mut v3: bool = v1 <= 122i32;
        v3
    } else {
        false
    };
    let mut v6: bool = if v4 {
        true
    } else {
        let mut v5: bool = v1 == 95i32;
        v5
    };
    if v6 {
        let mut v7: bool = word_char_60(c);
        let mut v9: bool = if v7 {
            true
        } else {
            let mut v8: bool = c == 46i32;
            v8
        };
        let mut v11: bool = if v9 {
            true
        } else {
            let v10: bool = c == 39i32;
            v10
        };
        let mut v13: bool = if v11 {
            true
        } else {
            let mut v12: bool = c == 34i32;
            v12
        };
        let mut v14: bool = v13 == false;
        v14
    } else {
        false
    }
}
fn stops_application_210(mut v0: i32) -> bool {
    let mut v1: bool = 61i32 == v0;
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = 58i32 == v0;
        v2
    };
    let mut v5: bool = if v3 {
        true
    } else {
        let mut v4: bool = 59i32 == v0;
        v4
    };
    let mut v7: bool = if v5 {
        true
    } else {
        let mut v6: bool = 44i32 == v0;
        v6
    };
    let mut v9: bool = if v7 {
        true
    } else {
        let mut v8: bool = 93i32 == v0;
        v8
    };
    let mut v11: bool = if v9 {
        true
    } else {
        let v10: bool = 125i32 == v0;
        v10
    };
    let mut v13: bool = if v11 {
        true
    } else {
        let mut v12: bool = 41i32 == v0;
        v12
    };
    let mut v15: bool = if v13 {
        true
    } else {
        let mut v14: bool = 124i32 == v0;
        v14
    };
    let v17: bool = if v15 {
        true
    } else {
        let v16: bool = 32i32 == v0;
        v16
    };
    let v19: bool = if v17 {
        true
    } else {
        let v18: bool = 9i32 == v0;
        v18
    };
    let v21: bool = if v19 {
        true
    } else {
        let mut v20: bool = 10i32 == v0;
        v20
    };
    if v21 {
        true
    } else {
        let v22: bool = 13i32 == v0;
        v22
    }
}
fn spaced_application_209(mut v0: &Rc<UH3>) -> bool {
    match &**v0 {
        UH3::UH3_Cons(c, _) => {
            let mut c: i32 = *c;
            let mut v3: bool = stops_application_210(c);
            let mut v4: bool = v3 == false;
            v4
        }
        UH3::UH3_Nil => {
            true
        }
    }
}
fn closure25() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        let mut v1: bool = v0 == 32i32;
        if v1 {
            true
        } else {
            let mut v2: bool = v0 == 9i32;
            v2
        }
    }); } CLOSURE.with(|closure| closure.clone())
}
fn applies_after_208(mut cps: Rc<UH3>) -> bool {
    let mut f: Rc<dyn Fn(i32) -> bool> = closure25();
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut spaces_v3, mut spaces_v4): (Rc<UH3>, Rc<UH3>) = run_while_58(f, cps.clone(), acc);
    match Rc::unwrap_or_clone(cps) {
        UH3::UH3_Cons(v5, _) => {
            let mut v5: i32 = v5;
            let mut v7: bool = v5 == 40i32;
            if v7 {
                true
            } else {
                let mut v8: bool = v5 == 32i32;
                let v10: bool = if v8 {
                    true
                } else {
                    let mut v9: bool = v5 == 9i32;
                    v9
                };
                if v10 {
                    spaced_application_209(&spaces_v4)
                } else {
                    false
                }
            }
        }
        UH3::UH3_Nil => {
            false
        }
    }
}
fn application_in_206(mut prev_v0: i32, mut cps_v1: Rc<UH3>) -> bool {
    loop {
        match &*cps_v1 {
            UH3::UH3_Cons(c, cps_v3) => {
                let mut c: i32 = *c;
                let cps_v3: Rc<UH3> = cps_v3.clone();
                let mut v4: bool = name_start_207(prev_v0, c);
                if v4 {
                    let (mut w_v5, mut w_v6): (Rc<UH3>, Rc<UH3>) = ident_run_57(cps_v1);
                    let mut v7: bool = applies_after_208(w_v6.clone());
                    if v7 {
                        return true;
                    } else {
                        let prev_v8: i32 = last_point_112(w_v5, c);
                        (prev_v0, cps_v1) = (prev_v8, w_v6);
                        continue;
                    }
                } else {
                    (prev_v0, cps_v1) = (c, cps_v3);
                    continue;
                }
            }
            UH3::UH3_Nil => {
                return false;
            }
        }
    }
}
fn data_literal_188(mut nominals: Rc<UH0>, mut text: Rc<str>) -> bool {
    let mut bare: Rc<str> = literal_bare_189(nominals, text);
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
    let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("["); } LIT.with(|lit| lit.clone()) };
    let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("("); } LIT.with(|lit| lit.clone()) };
    let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(";["); } LIT.with(|lit| lit.clone()) };
    let mut v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v8: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v7));
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v5, v8));
    let v10: Rc<UH0> = Rc::new(UH0::UH0_Cons(v4, v9));
    let mut prefixes: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v10));
    let mut v12: bool = starts_with_any_204(prefixes, bare.clone());
    let v32: bool = if v12 {
        let mut v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
        let mut v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ? "); } LIT.with(|lit| lit.clone()) };
        let mut v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?> "); } LIT.with(|lit| lit.clone()) };
        let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":= "); } LIT.with(|lit| lit.clone()) };
        let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\ "); } LIT.with(|lit| lit.clone()) };
        let v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fun "); } LIT.with(|lit| lit.clone()) };
        let v19: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|>"); } LIT.with(|lit| lit.clone()) };
        let mut v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<|"); } LIT.with(|lit| lit.clone()) };
        let v21: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v22: Rc<UH0> = Rc::new(UH0::UH0_Cons(v20, v21));
        let v23: Rc<UH0> = Rc::new(UH0::UH0_Cons(v19, v22));
        let v24: Rc<UH0> = Rc::new(UH0::UH0_Cons(v18, v23));
        let v25: Rc<UH0> = Rc::new(UH0::UH0_Cons(v17, v24));
        let mut v26: Rc<UH0> = Rc::new(UH0::UH0_Cons(v16, v25));
        let mut v27: Rc<UH0> = Rc::new(UH0::UH0_Cons(v15, v26));
        let mut v28: Rc<UH0> = Rc::new(UH0::UH0_Cons(v14, v27));
        let mut parts: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v28));
        let v30: bool = contains_any_149(parts, bare.clone());
        let v31: bool = v30 == false;
        v31
    } else {
        false
    };
    if v32 {
        let mut prev: i32 = -1i32;
        let backend_v34: Rc<Vec<char>> = Rc::new((&*bare).chars().collect());
        let backend_v35: Rc<Vec<char>> = Rc::new((backend_v34).as_ref().iter().rev().cloned().collect::<Vec<_>>());
        let backend_v36: usize = (backend_v35).len();
        let mut x: i32 = ((backend_v36) as i32);
        let mut i: i32 = 0i32;
        let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let mut cps: Rc<UH3> = method56(backend_v35, x, i, acc);
        let v41: bool = application_in_206(prev, cps);
        let v42: bool = v41 == false;
        v42
    } else {
        false
    }
}
fn capital_start_214(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let mut x: i32 = ((backend_v3) as i32);
    let mut i: i32 = 0i32;
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x, i, acc);
    match Rc::unwrap_or_clone(v7) {
        UH3::UH3_Cons(v8, _) => {
            let mut v8: i32 = v8;
            let v10: bool = v8 >= 65i32;
            if v10 {
                let mut v11: bool = v8 <= 90i32;
                v11
            } else {
                false
            }
        }
        UH3::UH3_Nil => {
            false
        }
    }
}
fn applied_215(mut backend_v0: Rc<str>) -> bool {
    let mut prev: i32 = -1i32;
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let mut x: i32 = ((backend_v4) as i32);
    let mut i: i32 = 0i32;
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut cps: Rc<UH3> = method56(backend_v3, x, i, acc);
    application_in_206(prev, cps)
}
fn bound_vars_only_213(mut backend: Rc<str>) -> bool {
    let mut t: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: bool = &*t != "";
    let mut v5: bool = if v2 {
        let mut v3: bool = capital_start_214(t.clone());
        let mut v4: bool = v3 == false;
        v4
    } else {
        false
    };
    let v25: bool = if v5 {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ? "); } LIT.with(|lit| lit.clone()) };
        let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?> "); } LIT.with(|lit| lit.clone()) };
        let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":= "); } LIT.with(|lit| lit.clone()) };
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\ "); } LIT.with(|lit| lit.clone()) };
        let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fun "); } LIT.with(|lit| lit.clone()) };
        let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|>"); } LIT.with(|lit| lit.clone()) };
        let mut v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<|"); } LIT.with(|lit| lit.clone()) };
        let mut v14: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v14));
        let v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v12, v15));
        let v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v11, v16));
        let v18: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v17));
        let v19: Rc<UH0> = Rc::new(UH0::UH0_Cons(v9, v18));
        let mut v20: Rc<UH0> = Rc::new(UH0::UH0_Cons(v8, v19));
        let v21: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v20));
        let mut parts: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v21));
        let v23: bool = contains_any_149(parts, t.clone());
        let v24: bool = v23 == false;
        v24
    } else {
        false
    };
    let v29: bool = if v25 {
        let mut v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
        let mut v27: bool = t.contains(&*v26);
        let mut v28: bool = v27 == false;
        v28
    } else {
        false
    };
    if v29 {
        let v30: bool = applied_215(t);
        let v31: bool = v30 == false;
        v31
    } else {
        false
    }
}
fn scrutinee_line_216(mut backend_v0: Rc<str>) -> bool {
    let mut t: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let search_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = t.starts_with(&*search_v2);
    let mut v6: bool = if v3 {
        let search_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ?|"); } LIT.with(|lit| lit.clone()) };
        let mut v5: bool = t.ends_with(&*search_v4);
        v5
    } else {
        false
    };
    if v6 {
        let at_v7: i32 = 3i32;
        let mut backend_v8: Rc<str> = tail_after_53(at_v7, t);
        let mut old: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ?|"); } LIT.with(|lit| lit.clone()) };
        let mut new: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let backend_v11: Rc<str> = Rc::<str>::from(backend_v8.replace(&*old, &*new));
        let mut w: Rc<str> = Rc::<str>::from((backend_v11).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        identifier_166(w)
    } else {
        false
    }
}
fn method218(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v2, v3) => {
                let backend_v2: Rc<str> = backend_v2;
                let mut v3: Rc<UH0> = v3;
                let backend_v4: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("| "); } LIT.with(|lit| lit.clone()) };
                let mut v6: bool = backend_v4.starts_with(&*search);
                let mut s: i32 = if v6 {
                    let mut v7: i32 = v1.wrapping_add(1i32);
                    v7
                } else {
                    v1
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn arm_count_217(mut v0: Rc<UH0>) -> i32 {
    let mut s: i32 = 0i32;
    method218(v0, s)
}
fn projection_212(mut lines: Rc<UH0>) -> bool {
    let mut v1: Rc<UH0> = non_blank_141(lines);
    match Rc::unwrap_or_clone(v1) {
        UH0::UH0_Cons(l, ls) => {
            let mut l: Rc<str> = l;
            let mut ls: Rc<UH0> = ls;
            let mut arms: Rc<str> = joined_lines_174(ls.clone());
            let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("=>"); } LIT.with(|lit| lit.clone()) };
            let backend_v6: Option<usize> = arms.find(&*search);
            let mut x: Option<usize> = method152(backend_v6);
            let mut v8: Rc<dyn Fn((usize)) -> i32> = closure17();
            let mut v9: Option<i32> = x.map(|x| v8(x));
            let at_v11: i32 = v9.unwrap_or(-1i32);
            let mut v12: bool = scrutinee_line_216(l);
            let mut v15: bool = if v12 {
                let mut v13: i32 = arm_count_217(ls);
                let mut v14: bool = v13 == 1i32;
                v14
            } else {
                false
            };
            let v17: bool = if v15 {
                let v16: bool = at_v11 > 0i32;
                v16
            } else {
                false
            };
            if v17 {
                let at_v18: i32 = at_v11.wrapping_add(2i32);
                let mut rhs: Rc<str> = tail_after_53(at_v18, arms);
                bound_vars_only_213(rhs)
            } else {
                false
            }
        }
        UH0::UH0_Nil => {
            false
        }
    }
}
fn constructor_term_219(mut v0: Rc<UH0>, mut text: Rc<str>) -> bool {
    let mut fill: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\"\""); } LIT.with(|lit| lit.clone()) };
    let backend_v3: Rc<str> = without_literals_190(fill, text);
    let mut s: Rc<str> = Rc::<str>::from((backend_v3).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v5: Rc<str> = method199(v0, s);
    let mut bare: Rc<str> = Rc::<str>::from((backend_v5).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v7: bool = capital_start_214(bare.clone());
    let mut v27: bool = if v7 {
        let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
        let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ? "); } LIT.with(|lit| lit.clone()) };
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?> "); } LIT.with(|lit| lit.clone()) };
        let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":= "); } LIT.with(|lit| lit.clone()) };
        let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\ "); } LIT.with(|lit| lit.clone()) };
        let mut v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("fun "); } LIT.with(|lit| lit.clone()) };
        let mut v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|>"); } LIT.with(|lit| lit.clone()) };
        let mut v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("<|"); } LIT.with(|lit| lit.clone()) };
        let v16: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v15, v16));
        let v18: Rc<UH0> = Rc::new(UH0::UH0_Cons(v14, v17));
        let v19: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v18));
        let mut v20: Rc<UH0> = Rc::new(UH0::UH0_Cons(v12, v19));
        let v21: Rc<UH0> = Rc::new(UH0::UH0_Cons(v11, v20));
        let v22: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v21));
        let v23: Rc<UH0> = Rc::new(UH0::UH0_Cons(v9, v22));
        let mut parts: Rc<UH0> = Rc::new(UH0::UH0_Cons(v8, v23));
        let v25: bool = contains_any_149(parts, bare.clone());
        let mut v26: bool = v25 == false;
        v26
    } else {
        false
    };
    if v27 {
        let mut v28: bool = applied_215(bare);
        let v29: bool = v28 == false;
        v29
    } else {
        false
    }
}
fn structural_211(mut nominals: Rc<UH0>, mut body: Rc<UH0>, mut text: Rc<str>) -> bool {
    let mut v3: bool = constructor_term_219(nominals, text);
    if v3 {
        true
    } else {
        projection_212(body)
    }
}
fn method222(mut v0: Rc<UH7>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH7::UH7_Cons(p, v3) => {
            let mut p: Rc<UH3> = p;
            let mut v3: Rc<UH7> = v3;
            let mut v4: Rc<UH0> = method222(v3, s);
            let mut v5: Rc<str> = written_of_65(p);
            Rc::new(UH0::UH0_Cons(v5, v4))
        }
        UH7::UH7_Nil => {
            s
        }
    }
}
fn literal_pieces_221(mut text: Rc<str>) -> Rc<UH0> {
    let mut fill: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let (mut v2, mut v3): (Rc<UH3>, Rc<UH7>) = literal_split_of_191(fill, text);
    let s_v4: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH7> = method102(v3, s_v4);
    let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method222(v5, s_v6)
}
fn template_220(mut text: Rc<str>) -> bool {
    let mut fill: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Rc<str> = without_literals_190(fill.clone(), text.clone());
    let old_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("++#"); } LIT.with(|lit| lit.clone()) };
    let backend_v4: Rc<str> = Rc::<str>::from(backend_v2.replace(&*old_v3, &*fill));
    let old_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("^^"); } LIT.with(|lit| lit.clone()) };
    let backend_v6: Rc<str> = Rc::<str>::from(backend_v4.replace(&*old_v5, &*fill));
    let old_v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("("); } LIT.with(|lit| lit.clone()) };
    let mut backend_v8: Rc<str> = Rc::<str>::from(backend_v6.replace(&*old_v7, &*fill));
    let old_v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(")"); } LIT.with(|lit| lit.clone()) };
    let mut bare: Rc<str> = Rc::<str>::from(backend_v8.replace(&*old_v9, &*fill));
    let mut body: Rc<UH0> = literal_pieces_221(text);
    let mut v12: bool = match Rc::unwrap_or_clone(body) {
        UH0::UH0_Nil => {
            true
        }
        _ => {
            false
        }
    };
    let mut v13: bool = v12 != true;
    if v13 {
        let mut v14: Rc<str> = Rc::<str>::from((bare).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let mut v15: bool = &*v14 == "";
        v15
    } else {
        false
    }
}
fn body_weight_82(mut tlds: US4, mut nominals: Rc<UH0>, mut ls: Rc<UH0>) -> i32 {
    let mut text: Rc<str> = joined_lines_174(ls.clone());
    let mut v4: bool = data_literal_188(nominals.clone(), text.clone());
    let mut v6: bool = if v4 {
        true
    } else {
        structural_211(nominals, ls.clone(), text.clone())
    };
    if v6 {
        0i32
    } else {
        let mut v7: bool = template_220(text.clone());
        if v7 {
            let mut texts: Rc<UH0> = literal_pieces_221(text);
            heaviest_83(tlds, texts)
        } else {
            shaped_weight_127(tlds, ls, text)
        }
    }
}
fn after_equals_225(mut v0: Rc<UH0>) -> US14 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend, rest) => {
                let mut backend: Rc<str> = backend;
                let mut rest: Rc<UH0> = rest;
                let mut v4: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let mut v5: bool = &*v4 == "=";
                if v5 {
                    return US14::US14_Body(rest);
                } else {
                    v0 = rest;
                    continue;
                }
            }
            UH0::UH0_Nil => {
                return US14::US14_NoHeader;
            }
        }
    }
}
fn method227(mut v0: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: bool = v1 <= 0i32;
        if v2 {
            return -1i32;
        } else {
            let mut i: i32 = v1.wrapping_sub(1i32);
            let mut v4: u8 = v0.clone().as_bytes()[i as usize];
            let mut v5: bool = v4 == b' ';
            let mut v9: bool = if v5 {
                true
            } else {
                let mut v6: bool = v4 == b'\t';
                if v6 {
                    true
                } else {
                    let mut v7: bool = v4 == b'\r';
                    v7
                }
            };
            if v9 {
                v1 = i;
                continue;
            } else {
                return i;
            }
        }
    }
}
fn equals_line_226(mut backend_v0: Rc<str>) -> bool {
    let mut len: i32 = (backend_v0.clone().len() as i32);
    let backend_v2: i32 = method227(backend_v0.clone(), len);
    let backend_v3: Rc<str> = string_slice(&backend_v0, 0i32 as i64, backend_v2 as i64);
    let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ="); } LIT.with(|lit| lit.clone()) };
    let mut v5: bool = backend_v3.ends_with(&*search);
    v5
}
fn inline_at_230(mut backend_v0: Rc<str>) -> i32 {
    let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" = "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.find(&*search);
    let mut x: Option<usize> = method152(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x.map(|x| v4(x));
    let mut v7: i32 = v5.unwrap_or(-1i32);
    v7
}
fn has_inline_body_229(mut first: Rc<str>) -> bool {
    let mut at: i32 = inline_at_230(first.clone());
    let backend_v2: i32 = at.wrapping_add(3i32);
    let x_v3: usize = ((backend_v2) as usize);
    let backend_v4: i32 = backend_v2.wrapping_add(1i32);
    let x_v5: usize = ((backend_v4) as usize);
    let mut next: Rc<str> = Rc::<str>::from(&(first)[x_v3..x_v5]);
    let mut v7: bool = at >= 0i32;
    let v10: bool = if v7 {
        let mut v8: i32 = (first.len() as i32);
        let mut v9: bool = backend_v2 < v8;
        v9
    } else {
        false
    };
    let mut v12: bool = if v10 {
        let mut v11: bool = &*next != " ";
        v11
    } else {
        false
    };
    if v12 {
        let mut v13: bool = &*next != "\t";
        v13
    } else {
        false
    }
}
fn inline_line_228(mut first: Rc<str>) -> bool {
    let mut v1: bool = has_inline_body_229(first.clone());
    if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v3: bool = first.starts_with(&*v2);
        let mut v4: bool = v3 == false;
        v4
    } else {
        false
    }
}
fn inline_body_231(mut first: Rc<str>) -> Rc<str> {
    let mut at: i32 = inline_at_230(first.clone());
    let backend_v2: i32 = at.wrapping_add(3i32);
    let mut v3: i32 = (first.clone().len() as i32);
    let mut v4: i32 = v3.wrapping_sub(at);
    let backend_v5: i32 = v4.wrapping_sub(3i32);
    let x_v6: usize = ((backend_v2) as usize);
    let backend_v7: i32 = backend_v2.wrapping_add(backend_v5);
    let x_v8: usize = ((backend_v7) as usize);
    let mut v9: Rc<str> = Rc::<str>::from(&(first)[x_v6..x_v8]);
    v9
}
fn header_of_224(mut s: Rc<str>, mut rest: Rc<UH0>) -> US14 {
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///"); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":#"); } LIT.with(|lit| lit.clone()) };
    let mut v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v4));
    let mut prefixes: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v5));
    let mut v7: bool = starts_with_any_204(prefixes, s.clone());
    if v7 {
        US14::US14_NoHeader
    } else {
        let mut v9: bool = equals_line_226(s.clone());
        if v9 {
            US14::US14_Body(rest)
        } else {
            let mut v11: bool = inline_line_228(s.clone());
            if v11 {
                let mut v12: Rc<str> = inline_body_231(s);
                let mut v13: Rc<UH0> = Rc::new(UH0::UH0_Cons(v12, rest));
                US14::US14_Body(v13)
            } else {
                after_equals_225(rest)
            }
        }
    }
}
fn split_header_223(mut v0: &Rc<UH0>) -> US14 {
    match &**v0 {
        UH0::UH0_Cons(first, rest) => {
            let mut first: Rc<str> = first.clone();
            let mut rest: Rc<UH0> = rest.clone();
            header_of_224(first, rest)
        }
        UH0::UH0_Nil => {
            US14::US14_NoHeader
        }
    }
}
fn header_weight_81(mut tlds: US4, mut nominals: Rc<UH0>, mut lines: &Rc<UH0>, mut text: Rc<str>) -> i32 {
    let mut v4: US14 = split_header_223(lines);
    match v4 {
        US14::US14_Body(body) => {
            let mut body: Rc<UH0> = body;
            body_weight_82(tlds, nominals, body)
        }
        US14::US14_NoHeader => {
            weight_of_85(tlds, text)
        }
    }
}
fn drop_docs_233(mut v0: Rc<UH0>) -> Rc<UH0> {
    loop {
        match &*v0 {
            UH0::UH0_Cons(backend, lines) => {
                let mut backend: Rc<str> = backend.clone();
                let mut lines: Rc<UH0> = lines.clone();
                let search_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///"); } LIT.with(|lit| lit.clone()) };
                let mut v4: bool = backend.starts_with(&*search_v3);
                let mut v8: bool = if v4 {
                    let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///>"); } LIT.with(|lit| lit.clone()) };
                    let mut v6: bool = backend.starts_with(&*search_v5);
                    let mut v7: bool = v6 == false;
                    v7
                } else {
                    false
                };
                if v8 {
                    v0 = lines;
                    continue;
                } else {
                    return v0;
                }
            }
            UH0::UH0_Nil => {
                return { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            }
        }
    }
}
fn undocumented_232(mut lines: Rc<UH0>) -> Rc<UH0> {
    let mut rest: Rc<UH0> = drop_docs_233(lines.clone());
    match &*rest {
        UH0::UH0_Nil => {
            lines
        }
        _ => {
            rest
        }
    }
}
fn plain_ident_238(mut backend: Rc<str>) -> bool {
    let mut v1: bool = &*backend != "";
    if v1 {
        let search_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v3: bool = backend.contains(&*search_v2);
        let mut v4: bool = v3 == false;
        let mut v8: bool = if v4 {
            let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("("); } LIT.with(|lit| lit.clone()) };
            let mut v6: bool = backend.contains(&*search_v5);
            let mut v7: bool = v6 == false;
            v7
        } else {
            false
        };
        let mut v12: bool = if v8 {
            let search_v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(")"); } LIT.with(|lit| lit.clone()) };
            let v10: bool = backend.contains(&*search_v9);
            let mut v11: bool = v10 == false;
            v11
        } else {
            false
        };
        let v16: bool = if v12 {
            let search_v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\"); } LIT.with(|lit| lit.clone()) };
            let mut v14: bool = backend.contains(&*search_v13);
            let mut v15: bool = v14 == false;
            v15
        } else {
            false
        };
        if v16 {
            let search_v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
            let v18: bool = backend.contains(&*search_v17);
            let v19: bool = v18 == false;
            v19
        } else {
            false
        }
    } else {
        false
    }
}
fn drop_front_239(mut backend_v0: i32, mut backend_v1: Rc<str>) -> Rc<str> {
    let mut v2: i32 = (backend_v1.clone().len() as i32);
    let backend_v3: i32 = v2.wrapping_sub(backend_v0);
    let x_v4: usize = ((backend_v0) as usize);
    let backend_v5: i32 = backend_v0.wrapping_add(backend_v3);
    let x_v6: usize = ((backend_v5) as usize);
    let mut v7: Rc<str> = Rc::<str>::from(&(backend_v1)[x_v4..x_v6]);
    v7
}
fn export_line_237(mut backend_v0: Rc<str>) -> bool {
    let mut t: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let search_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("export \""); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = t.starts_with(&*search_v2);
    let mut rest: Rc<str> = if v3 {
        let n_v4: i32 = 8i32;
        drop_front_239(n_v4, t)
    } else {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v6
    };
    let search_v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\" "); } LIT.with(|lit| lit.clone()) };
    let mut backend_v9: Option<usize> = rest.find(&*search_v8);
    let x_v10: Option<usize> = method152(backend_v9);
    let mut v11: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v12: Option<i32> = x_v10.map(|x| v11(x));
    let mut close: i32 = v12.unwrap_or(-1i32);
    let mut v15: bool = close > 0i32;
    if v15 {
        let n_v16: i32 = close.wrapping_add(2i32);
        let mut s: Rc<str> = drop_front_239(n_v16, rest);
        plain_ident_238(s)
    } else {
        false
    }
}
fn export_body_236(mut v0: Rc<UH0>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend, body) => {
                let mut backend: Rc<str> = backend;
                let mut body: Rc<UH0> = body;
                let mut v3: bool = match &*body {
                    UH0::UH0_Nil => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                if v3 {
                    let mut v4: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let mut v5: bool = &*v4 == "0i32";
                    return v5;
                } else {
                    let mut v6: bool = export_line_237(backend);
                    if v6 {
                        v0 = body;
                        continue;
                    } else {
                        return false;
                    }
                }
            }
            UH0::UH0_Nil => {
                return false;
            }
        }
    }
}
fn method240(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend, v3) => {
            let mut backend: Rc<str> = backend;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method240(v3, s);
            let mut v5: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v6: bool = &*v5 != "";
            if v6 {
                Rc::new(UH0::UH0_Cons(backend, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn export_table_235(mut s_v0: Rc<str>) -> bool {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = method240(v2, s_v3);
    match Rc::unwrap_or_clone(v4) {
        UH0::UH0_Cons(backend, lines) => {
            let mut backend: Rc<str> = backend;
            let mut lines: Rc<UH0> = lines;
            let mut v7: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v8: bool = &*v7 == ":= main () : i32 =";
            if v8 {
                export_body_236(lines)
            } else {
                false
            }
        }
        UH0::UH0_Nil => {
            false
        }
    }
}
fn host_body_242(mut v0: Rc<UH0>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend, body) => {
                let mut backend: Rc<str> = backend;
                let mut body: Rc<UH0> = body;
                let mut v3: bool = match &*body {
                    UH0::UH0_Nil => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                if v3 {
                    let mut v4: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let mut v5: bool = &*v4 == "\"\"\"";
                    return v5;
                } else {
                    let mut search: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("        "); } LIT.with(|lit| lit.clone()) };
                    let mut v7: bool = backend.starts_with(&*search);
                    if v7 {
                        v0 = body;
                        continue;
                    } else {
                        return false;
                    }
                }
            }
            UH0::UH0_Nil => {
                return false;
            }
        }
    }
}
fn method243(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method243(v3, s);
            let mut v5: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v6: bool = &*v5 != "";
            if v6 {
                Rc::new(UH0::UH0_Cons(backend_v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn host_global_241(mut s_v0: Rc<str>) -> bool {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let lines_v4: Rc<UH0> = method243(v2, s_v3);
    match Rc::unwrap_or_clone(lines_v4) {
        UH0::UH0_Cons(_, v6) => {
            let mut v6: Rc<UH0> = v6;
            match Rc::unwrap_or_clone(v6) {
                UH0::UH0_Cons(backend, lines_v8) => {
                    let mut backend: Rc<str> = backend;
                    let lines_v8: Rc<UH0> = lines_v8;
                    let mut v9: Rc<str> = Rc::<str>::from((backend).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v10: bool = &*v9 == "global \"\"\"";
                    if v10 {
                        host_body_242(lines_v8)
                    } else {
                        false
                    }
                }
                _ => {
                    false
                }
            }
        }
        _ => {
            false
        }
    }
}
fn declared_block_234(mut text: Rc<str>) -> bool {
    let mut v1: bool = host_global_241(text.clone());
    if v1 {
        true
    } else {
        export_table_235(text)
    }
}
fn ruled_weight_80(mut tlds: US4, mut nominals: Rc<UH0>, mut s_v2: Rc<str>) -> i32 {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let lines_v4: Rc<UH0> = split_list_36(separator, s_v2.clone());
    let lines_v5: Rc<UH0> = undocumented_232(lines_v4);
    let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":|"); } LIT.with(|lit| lit.clone()) };
    let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":=="); } LIT.with(|lit| lit.clone()) };
    let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":!"); } LIT.with(|lit| lit.clone()) };
    let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("type "); } LIT.with(|lit| lit.clone()) };
    let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("union "); } LIT.with(|lit| lit.clone()) };
    let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nominal "); } LIT.with(|lit| lit.clone()) };
    let mut v12: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v13: Rc<UH0> = Rc::new(UH0::UH0_Cons(v11, v12));
    let mut v14: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v13));
    let mut v15: Rc<UH0> = Rc::new(UH0::UH0_Cons(v9, v14));
    let v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v8, v15));
    let v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v16));
    let mut prefixes: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v17));
    let s_v19: Rc<str> = joined_lines_174(lines_v5.clone());
    let mut v20: bool = starts_with_any_204(prefixes, s_v19);
    let v22: bool = if v20 {
        true
    } else {
        declared_block_234(s_v2.clone())
    };
    if v22 {
        0i32
    } else {
        header_weight_81(tlds, nominals, &lines_v5, s_v2)
    }
}
fn no_tlds_245() -> US4 {
    let mut v0: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    US4::US4_Listed(v0)
}
fn method248(mut v0: &Rc<RefCell<Mut1>>, mut x: Rc<str>) -> () {
    let mut s: Rc<str> = v0.borrow().l0.clone();
    let mut v3: Rc<str> = string_concat(&[&*s, &*x]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_247(mut x: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let mut result: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x));
    method248(&result, s_v3);
    let mut v4: Rc<str> = result.borrow().l0.clone();
    v4
}
fn header_text_246(mut x: i32) -> Rc<str> {
    let mut b: Rc<str> = format_real_247(x);
    let mut v3: Rc<str> = string_concat(&["c", &*b, " 1/1\n"]);
    v3
}
fn cell_limit_244(mut k: i32) -> i32 {
    let mut tlds: US4 = no_tlds_245();
    let mut s: Rc<str> = header_text_246(k);
    let mut v3: i32 = text_weight_87(tlds, s);
    let mut v4: i32 = weight_value_86(v3);
    let mut v5: i32 = 280i32.wrapping_sub(v4);
    v5
}
fn ruled_finding_250(mut v0: i32, mut v1: i32, mut v2: i32) -> US5 {
    let mut v3: US7 = US7::US7_OverRuled(v0, v1, v2);
    US5::US5_RuledFinding(v3)
}
fn finding_of_249(mut o_v0: i32, mut o_v1: i32, mut o_v2: i32) -> US5 {
    ruled_finding_250(o_v0, o_v1, o_v2)
}
fn ruled_add_79(mut tlds: US4, mut nominals: Rc<UH0>, mut row: i32, mut block: Rc<str>, mut k: i32, mut v5: Rc<UH4>) -> Rc<UH4> {
    let mut w: i32 = ruled_weight_80(tlds, nominals, block);
    let mut limit: i32 = cell_limit_244(k);
    let mut v8: i32 = weight_value_86(w);
    let mut v9: i32 = weight_value_86(limit);
    let v10: bool = v8 > v9;
    if v10 {
        let mut v11: US5 = finding_of_249(row, w, limit);
        Rc::new(UH4::UH4_Cons(v11, v5))
    } else {
        v5
    }
}
fn ruled_from_77(mut tlds: US4, mut nominals: Rc<UH0>, mut v2: Rc<UH5>, mut k_v3: i32, mut acc_v4: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH5::UH5_Cons(b_v7, b_v8, bs) => {
                let b_v7: i32 = b_v7;
                let b_v8: Rc<str> = b_v8;
                let mut bs: Rc<UH5> = bs;
                let k_v10: i32 = k_v3.wrapping_add(1i32);
                let acc_v11: Rc<UH4> = ruled_add_79(tlds.clone(), nominals.clone(), b_v7, b_v8, k_v3, acc_v4);
                (v2, k_v3, acc_v4) = (bs, k_v10, acc_v11);
                continue;
            }
            UH5::UH5_Nil => {
                let mut s: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                return method78(acc_v4, s);
            }
        }
    }
}
fn method252(mut v0: Rc<UH5>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, v3, v4) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH5> = v4;
                let mut s: Rc<UH5> = Rc::new(UH5::UH5_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn base_lines_254(mut a: &Rc<RefCell<Vec<Rc<str>>>>, mut backend: i32, mut v2: Rc<UH0>) -> Rc<UH0> {
    let a_ref = a.borrow();
    loop {
        let mut v3: bool = backend < 0i32;
        if v3 {
            return v2;
        } else {
            let mut i: i32 = backend.wrapping_sub(1i32);
            let mut v5: Rc<str> = a_ref[backend as usize].clone();
            let mut acc: Rc<UH0> = Rc::new(UH0::UH0_Cons(v5, v2));
            (backend, v2) = (i, acc);
            continue;
        }
    }
}
fn source_lines_253(mut backend_v0: Rc<str>) -> Rc<UH0> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\r\n"); } LIT.with(|lit| lit.clone()) };
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let backend_v3: Rc<str> = Rc::<str>::from(backend_v0.replace(&*v1, &*separator));
    let mut a: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v3.split(&*separator).map(|x| Rc::<str>::from(x)).collect::<Vec<Rc<str>>>()));
    let mut v5: i32 = (a.borrow().len() as i32);
    let i_v6: i32 = v5.wrapping_sub(1i32);
    let mut acc: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    base_lines_254(&a, i_v6, acc)
}
fn blank_seen_257(mut v0: Rc<UH5>, mut v1: Rc<UH0>, mut v2: i32, mut v3: i32, mut v4: bool) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let mut v5: i32 = v3.wrapping_add(1i32);
    (v0, v1, v2, v5, v4)
}
fn method260(mut v0: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: bool = v1 <= 0i32;
        if v2 {
            return -1i32;
        } else {
            let mut i: i32 = v1.wrapping_sub(1i32);
            let mut v4: u8 = v0.clone().as_bytes()[i as usize];
            let mut v5: bool = v4 == b' ';
            let mut v9: bool = if v5 {
                true
            } else {
                let mut v6: bool = v4 == b'\t';
                if v6 {
                    true
                } else {
                    let mut v7: bool = v4 == b'\n';
                    v7
                }
            };
            if v9 {
                v1 = i;
                continue;
            } else {
                return i;
            }
        }
    }
}
fn finished_259(mut v0: Rc<UH5>, mut cur: Rc<UH0>, mut v2: i32, mut v3: i32, mut v4: bool) -> Rc<UH5> {
    match &*cur {
        UH0::UH0_Nil => {
            v0
        }
        _ => {
            let mut s: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let mut ls: Rc<UH0> = method37(cur, s);
            let backend_v7: Rc<str> = joined_lines_174(ls);
            let mut len: i32 = (backend_v7.clone().len() as i32);
            let mut backend_v9: i32 = method260(backend_v7.clone(), len);
            let v10: Rc<str> = string_slice(&backend_v7, 0i32 as i64, backend_v9 as i64);
            Rc::new(UH5::UH5_Cons(v2, v10, v0))
        }
    }
}
fn new_block_258(mut s_v0: Rc<UH5>, mut s_v1: Rc<UH0>, mut s_v2: i32, mut s_v3: i32, mut s_v4: bool, mut v5: i32, mut v6: Rc<str>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let mut v7: Rc<UH5> = finished_259(s_v0, s_v1, s_v2, s_v3, s_v4);
    let mut v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v8));
    (v7, v9, v5, 0i32, true)
}
fn blank_lines_262(mut v0: i32, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        let mut v2: bool = v0 <= 0i32;
        if v2 {
            return v1;
        } else {
            let mut n: i32 = v0.wrapping_sub(1i32);
            let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            let mut acc: Rc<UH0> = Rc::new(UH0::UH0_Cons(v4, v1));
            (v0, v1) = (n, acc);
            continue;
        }
    }
}
fn grown_261(mut v0: Rc<UH5>, mut acc: Rc<UH0>, mut v2: i32, mut n: i32, mut v4: bool, mut v5: i32, mut v6: Rc<str>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let mut start: i32 = if v4 {
        v2
    } else {
        v5
    };
    let mut v8: Rc<UH0> = blank_lines_262(n, acc);
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v8));
    (v0, v9, start, 0i32, true)
}
fn opens_block_263(mut v0: &Rc<UH5>, mut v1: &Rc<UH0>, mut v2: i32, mut v3: i32, mut v4: bool, mut backend: Rc<str>) -> bool {
    let mut v6: bool = v3 > 0i32;
    let mut v7: bool = v6 && v4;
    if v7 {
        let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v9: bool = backend.starts_with(&*v8);
        let mut v12: bool = if v9 {
            true
        } else {
            let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
            let mut v11: bool = backend.starts_with(&*v10);
            v11
        };
        let mut v13: bool = v12 == false;
        v13
    } else {
        false
    }
}
fn scan_line_256(mut s_v0: Rc<UH5>, mut s_v1: Rc<UH0>, mut s_v2: i32, mut s_v3: i32, mut s_v4: bool, mut row: i32, mut line: Rc<str>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let mut v7: bool = &*line == "";
    let (mut v29, mut v30, mut v31, mut v32, mut v33): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = if v7 {
        let (mut v8, mut v9, mut v10, mut v11, mut v12): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = blank_seen_257(s_v0, s_v1, s_v2, s_v3, s_v4);
        (v8, v9, v10, v11, v12)
    } else {
        let mut v13: bool = opens_block_263(&s_v0, &s_v1, s_v2, s_v3, s_v4, line.clone());
        let (mut v24, mut v25, mut v26, mut v27, mut v28): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = if v13 {
            let (mut v14, mut v15, mut v16, mut v17, mut v18): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = new_block_258(s_v0, s_v1, s_v2, s_v3, s_v4, row, line);
            (v14, v15, v16, v17, v18)
        } else {
            let (mut v19, mut v20, mut v21, mut v22, mut v23): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = grown_261(s_v0, s_v1, s_v2, s_v3, s_v4, row, line);
            (v19, v20, v21, v22, v23)
        };
        (v24, v25, v26, v27, v28)
    };
    (v29, v30, v31, v32, v33)
}
fn scan_lines_255(mut s_v0: Rc<UH5>, mut s_v1: Rc<UH0>, mut s_v2: i32, mut s_v3: i32, mut s_v4: bool, mut row_v5: i32, mut v6: Rc<UH0>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    loop {
        match &*v6 {
            UH0::UH0_Nil => {
                return (s_v0, s_v1, s_v2, s_v3, s_v4);
            }
            _ => {
                match Rc::unwrap_or_clone(v6) {
                    UH0::UH0_Cons(line, lines) => {
                        let mut line: Rc<str> = line;
                        let mut lines: Rc<UH0> = lines;
                        let (mut s_v9, mut s_v10, mut s_v11, mut s_v12, mut s_v13): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = scan_line_256(s_v0, s_v1, s_v2, s_v3, s_v4, row_v5, line);
                        let row_v14: i32 = row_v5.wrapping_add(1i32);
                        (s_v0, s_v1, s_v2, s_v3, s_v4, row_v5, v6) = (s_v9, s_v10, s_v11, s_v12, s_v13, row_v14, lines);
                        continue;
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
fn blocks_251(mut source: Rc<str>) -> Rc<UH5> {
    let s_v1: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
    let s_v2: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let s_v3: i32 = 1i32;
    let s_v4: i32 = 0i32;
    let s_v5: bool = false;
    let mut row: i32 = 1i32;
    let mut lines: Rc<UH0> = source_lines_253(source);
    let (mut s_v8, mut s_v9, mut s_v10, mut s_v11, mut s_v12): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = scan_lines_255(s_v1, s_v2, s_v3, s_v4, s_v5, row, lines);
    let mut v13: Rc<UH5> = finished_259(s_v8, s_v9, s_v10, s_v11, s_v12);
    let s_v14: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
    method252(v13, s_v14)
}
fn ruled_over_76(mut tlds: US4, mut nominals: Rc<UH0>, mut source: Rc<str>) -> Rc<UH4> {
    let mut bs: Rc<UH5> = blocks_251(source);
    let mut k: i32 = 1i32;
    let mut acc: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    ruled_from_77(tlds, nominals, bs, k, acc)
}
fn block_over_267(mut tlds: US4, mut v1: i32, mut s: Rc<str>, mut k: i32) -> (i32, i32, i32) {
    let mut v4: i32 = text_weight_87(tlds, s);
    let mut v5: i32 = cell_limit_244(k);
    (v1, v4, v5)
}
fn budget_finding_268(mut v0: i32, mut v1: i32, mut v2: i32) -> US5 {
    let mut v3: US6 = US6::US6_OverBudget(v0, v1, v2);
    US5::US5_BudgetFinding(v3)
}
fn block_finding_266(mut tlds: US4, mut b_v1: i32, mut b_v2: Rc<str>, mut k: i32, mut v4: Rc<UH4>) -> Rc<UH4> {
    let (mut o_v5, mut o_v6, mut o_v7): (i32, i32, i32) = block_over_267(tlds, b_v1, b_v2, k);
    let mut v8: i32 = weight_value_86(o_v6);
    let mut v9: i32 = weight_value_86(o_v7);
    let v10: bool = v8 > v9;
    if v10 {
        let mut v11: US5 = budget_finding_268(o_v5, o_v6, o_v7);
        Rc::new(UH4::UH4_Cons(v11, v4))
    } else {
        v4
    }
}
fn over_from_265(mut tlds: US4, mut v1: Rc<UH5>, mut k_v2: i32, mut a: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH5::UH5_Cons(b, text, bs) => {
                let mut b: i32 = b;
                let mut text: Rc<str> = text;
                let mut bs: Rc<UH5> = bs;
                let k_v9: i32 = k_v2.wrapping_add(1i32);
                let v10: bool = declared_block_234(text.clone());
                let mut acc: Rc<UH4> = if v10 {
                    a
                } else {
                    block_finding_266(tlds.clone(), b, text, k_v2, a)
                };
                (v1, k_v2, a) = (bs, k_v9, acc);
                continue;
            }
            UH5::UH5_Nil => {
                let mut s: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                return method78(a, s);
            }
        }
    }
}
fn over_budget_264(mut tlds: US4, mut source: Rc<str>) -> Rc<UH4> {
    let mut bs: Rc<UH5> = blocks_251(source);
    let mut k: i32 = 1i32;
    let mut acc: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    over_from_265(tlds, bs, k, acc)
}
fn rewrite_finding_271(mut v0: US9, mut v1: i32, mut v2: i32, mut v3: Rc<str>) -> US5 {
    let mut v4: US8 = US8::US8_Rewritten(v0, v1, v2, v3);
    US5::US5_RewriteFinding(v4)
}
fn method270(mut v0: Rc<UH9>, mut s: Rc<UH4>) -> Rc<UH4> {
    match Rc::unwrap_or_clone(v0) {
        UH9::UH9_Cons(r_v2, r_v3, r_v4, r_v5, v6) => {
            let r_v2: US9 = r_v2;
            let r_v3: i32 = r_v3;
            let r_v4: i32 = r_v4;
            let r_v5: Rc<str> = r_v5;
            let mut v6: Rc<UH9> = v6;
            let mut v7: Rc<UH4> = method270(v6, s);
            let mut v8: US5 = rewrite_finding_271(r_v2, r_v3, r_v4, r_v5);
            Rc::new(UH4::UH4_Cons(v8, v7))
        }
        UH9::UH9_Nil => {
            s
        }
    }
}
fn method273(mut v0: Rc<UH9>, mut v1: Rc<UH9>) -> Rc<UH9> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH9::UH9_Cons(v2, v3, v4, v5, v6) => {
                let mut v2: US9 = v2;
                let mut v3: i32 = v3;
                let mut v4: i32 = v4;
                let mut v5: Rc<str> = v5;
                let mut v6: Rc<UH9> = v6;
                let mut s: Rc<UH9> = Rc::new(UH9::UH9_Cons(v2, v3, v4, v5, v1));
                (v0, v1) = (v6, s);
                continue;
            }
            UH9::UH9_Nil => {
                return v1;
            }
        }
    }
}
fn method279(mut v0: Rc<UH9>, mut s: Rc<UH9>) -> Rc<UH9> {
    match Rc::unwrap_or_clone(v0) {
        UH9::UH9_Cons(v2, v3, v4, v5, v6) => {
            let mut v2: US9 = v2;
            let mut v3: i32 = v3;
            let mut v4: i32 = v4;
            let mut v5: Rc<str> = v5;
            let mut v6: Rc<UH9> = v6;
            let mut v7: Rc<UH9> = method279(v6, s);
            Rc::new(UH9::UH9_Cons(v2, v3, v4, v5, v7))
        }
        UH9::UH9_Nil => {
            s
        }
    }
}
fn merged_278(mut f: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut s_v1: Rc<UH9>, mut s_v2: Rc<UH9>, mut v3: Rc<UH9>) -> Rc<UH9> {
    loop {
        match &*s_v1 {
            UH9::UH9_Cons(v7, v8, v9, v10, a) => {
                let mut v7: US9 = v7.clone();
                let mut v8: i32 = *v8;
                let mut v9: i32 = *v9;
                let v10: Rc<str> = v10.clone();
                let mut a: Rc<UH9> = a.clone();
                match &*s_v2 {
                    UH9::UH9_Cons(v15, v16, v17, v18, b) => {
                        let mut v15: US9 = v15.clone();
                        let v16: i32 = *v16;
                        let v17: i32 = *v17;
                        let v18: Rc<str> = v18.clone();
                        let mut b: Rc<UH9> = b.clone();
                        let mut v20: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = f(v15.clone(), v16, v17, v18.clone());
                        let v21: bool = v20(v7.clone(), v8, v9, v10.clone());
                        if v21 {
                            let o_v22: Rc<UH9> = Rc::new(UH9::UH9_Cons(v15, v16, v17, v18, v3));
                            (s_v2, v3) = (b, o_v22);
                            continue;
                        } else {
                            let o_v24: Rc<UH9> = Rc::new(UH9::UH9_Cons(v7, v8, v9, v10, v3));
                            (s_v1, v3) = (a, o_v24);
                            continue;
                        }
                    }
                    UH9::UH9_Nil => {
                        let s_v12: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                        let mut v13: Rc<UH9> = method273(v3, s_v12);
                        return method279(v13, s_v1);
                    }
                }
            }
            UH9::UH9_Nil => {
                let s_v4: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                let mut v5: Rc<UH9> = method273(v3, s_v4);
                return method279(v5, s_v2);
            }
        }
    }
}
fn merged_pairs_277(mut f: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut v1: Rc<UH10>) -> Rc<UH10> {
    match &*v1 {
        UH10::UH10_Cons(a, v3) => {
            let mut a: Rc<UH9> = a.clone();
            let mut v3: Rc<UH10> = v3.clone();
            match Rc::unwrap_or_clone(v3) {
                UH10::UH10_Cons(b, runs) => {
                    let mut b: Rc<UH9> = b;
                    let mut runs: Rc<UH10> = runs;
                    let mut o: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                    let mut v7: Rc<UH9> = merged_278(f.clone(), a, b, o);
                    let mut v8: Rc<UH10> = merged_pairs_277(f, runs);
                    Rc::new(UH10::UH10_Cons(v7, v8))
                }
                _ => {
                    v1
                }
            }
        }
        _ => {
            v1
        }
    }
}
fn merged_all_276(mut first: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut runs_v1: Rc<UH10>) -> Rc<UH9> {
    loop {
        match &*runs_v1 {
            UH10::UH10_Cons(v3, v4) => {
                let mut v3: Rc<UH9> = v3.clone();
                let mut v4: Rc<UH10> = v4.clone();
                match Rc::unwrap_or_clone(v4) {
                    UH10::UH10_Nil => {
                        return v3;
                    }
                    _ => {
                        let runs_v5: Rc<UH10> = merged_pairs_277(first.clone(), runs_v1);
                        runs_v1 = runs_v5;
                        continue;
                    }
                }
            }
            UH10::UH10_Nil => {
                return { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
            }
        }
    }
}
fn method281(mut v0: Rc<UH10>, mut v1: Rc<UH10>) -> Rc<UH10> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH10::UH10_Cons(v2, v3) => {
                let mut v2: Rc<UH9> = v2;
                let mut v3: Rc<UH10> = v3;
                let mut s: Rc<UH10> = Rc::new(UH10::UH10_Cons(v2, v1));
                (v0, v1) = (v3, s);
                continue;
            }
            UH10::UH10_Nil => {
                return v1;
            }
        }
    }
}
fn falling_282(mut first: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut v1: Rc<UH9>, mut v2: Rc<UH9>) -> (Rc<UH9>, Rc<UH9>) {
    loop {
        match &*v1 {
            UH9::UH9_Cons(v3, v4, v5, v6, l) => {
                let mut v3: US9 = v3.clone();
                let mut v4: i32 = *v4;
                let mut v5: i32 = *v5;
                let mut v6: Rc<str> = v6.clone();
                let mut l: Rc<UH9> = l.clone();
                let v16: bool = match &*v2 {
                    UH9::UH9_Cons(v8, v9, v10, v11, _) => {
                        let mut v8: US9 = v8.clone();
                        let mut v9: i32 = *v9;
                        let v10: i32 = *v10;
                        let mut v11: Rc<str> = v11.clone();
                        let mut v13: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = first(v3.clone(), v4, v5, v6.clone());
                        v13(v8, v9, v10, v11)
                    }
                    UH9::UH9_Nil => {
                        true
                    }
                };
                if v16 {
                    let mut cur: Rc<UH9> = Rc::new(UH9::UH9_Cons(v3, v4, v5, v6, v2));
                    (v1, v2) = (l, cur);
                    continue;
                } else {
                    return (v2, v1);
                }
            }
            _ => {
                return (v2, v1);
            }
        }
    }
}
fn rising_283(mut first: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut v1: Rc<UH9>, mut v2: Rc<UH9>) -> (Rc<UH9>, Rc<UH9>) {
    loop {
        match &*v1 {
            UH9::UH9_Cons(v3, v4, v5, v6, l) => {
                let mut v3: US9 = v3.clone();
                let mut v4: i32 = *v4;
                let mut v5: i32 = *v5;
                let mut v6: Rc<str> = v6.clone();
                let mut l: Rc<UH9> = l.clone();
                let v17: bool = match &*v2 {
                    UH9::UH9_Cons(v8, v9, v10, v11, _) => {
                        let mut v8: US9 = v8.clone();
                        let mut v9: i32 = *v9;
                        let v10: i32 = *v10;
                        let mut v11: Rc<str> = v11.clone();
                        let mut v13: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = first(v3.clone(), v4, v5, v6.clone());
                        let mut v14: bool = v13(v8, v9, v10, v11);
                        let mut v15: bool = v14 == false;
                        v15
                    }
                    UH9::UH9_Nil => {
                        true
                    }
                };
                if v17 {
                    let mut cur: Rc<UH9> = Rc::new(UH9::UH9_Cons(v3, v4, v5, v6, v2));
                    (v1, v2) = (l, cur);
                    continue;
                } else {
                    let s_v21: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                    let v22: Rc<UH9> = method273(v2, s_v21);
                    return (v22, v1);
                }
            }
            _ => {
                let s_v25: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                let mut v26: Rc<UH9> = method273(v2, s_v25);
                return (v26, v1);
            }
        }
    }
}
fn runs_of_280(mut first: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut l_v1: Rc<UH9>, mut v2: Rc<UH10>) -> Rc<UH10> {
    loop {
        match &*l_v1 {
            UH9::UH9_Cons(v5, v6, v7, v8, v9) => {
                let mut v5: US9 = v5.clone();
                let mut v6: i32 = *v6;
                let mut v7: i32 = *v7;
                let mut v8: Rc<str> = v8.clone();
                let mut v9: Rc<UH9> = v9.clone();
                match Rc::unwrap_or_clone(v9) {
                    UH9::UH9_Cons(v10, v11, v12, v13, _) => {
                        let v10: US9 = v10;
                        let mut v11: i32 = v11;
                        let mut v12: i32 = v12;
                        let mut v13: Rc<str> = v13;
                        let mut v15: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = first(v10, v11, v12, v13);
                        let v16: bool = v15(v5, v6, v7, v8);
                        if v16 {
                            let cur_v17: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                            let (mut v18, mut l_v19): (Rc<UH9>, Rc<UH9>) = falling_282(first.clone(), l_v1, cur_v17);
                            let acc_v20: Rc<UH10> = Rc::new(UH10::UH10_Cons(v18, v2));
                            (l_v1, v2) = (l_v19, acc_v20);
                            continue;
                        } else {
                            let cur_v22: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                            let (mut v23, mut l_v24): (Rc<UH9>, Rc<UH9>) = rising_283(first.clone(), l_v1, cur_v22);
                            let acc_v25: Rc<UH10> = Rc::new(UH10::UH10_Cons(v23, v2));
                            (l_v1, v2) = (l_v24, acc_v25);
                            continue;
                        }
                    }
                    _ => {
                        let cur_v28: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                        let (mut v29, mut l_v30): (Rc<UH9>, Rc<UH9>) = rising_283(first.clone(), l_v1, cur_v28);
                        let acc_v31: Rc<UH10> = Rc::new(UH10::UH10_Cons(v29, v2));
                        (l_v1, v2) = (l_v30, acc_v31);
                        continue;
                    }
                }
            }
            UH9::UH9_Nil => {
                let mut s: Rc<UH10> = { thread_local!{ static CASE: Rc<UH10> = Rc::new(UH10::UH10_Nil); } CASE.with(|case| case.clone()) };
                return method281(v2, s);
            }
        }
    }
}
fn sorted_by_275(mut first: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut l: Rc<UH9>) -> Rc<UH9> {
    let mut acc: Rc<UH10> = { thread_local!{ static CASE: Rc<UH10> = Rc::new(UH10::UH10_Nil); } CASE.with(|case| case.clone()) };
    let mut runs: Rc<UH10> = runs_of_280(first.clone(), l, acc);
    merged_all_276(first, runs)
}
fn by_column_284(mut v0: US9, mut v1: i32, mut v2: i32, mut v3: &Rc<str>, mut v4: US9, mut v5: i32, mut v6: i32, mut v7: &Rc<str>) -> bool {
    let mut v8: bool = v2 < v6;
    v8
}
fn closure27(mut v0: US9, mut v1: i32, mut v2: i32, mut v3: Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> {
    Rc::new(move |mut v4: US9, mut v5: i32, mut v6: i32, mut v7: Rc<str>| -> bool {
        by_column_284(v0.clone(), v1, v2, &v3, v4, v5, v6, &v7)
    })
}
fn closure26() -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>> = Rc::new(move |mut v0: US9, mut v1: i32, mut v2: i32, mut v3: Rc<str>| -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> {
        closure27(v0, v1, v2, v3)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn word_point_291(mut c: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c == 95i32;
        v2
    };
    if v3 {
        true
    } else {
        wide_word_109(c)
    }
}
fn closure28() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        word_point_291(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn letter_point_294(mut c: i32) -> bool {
    let mut v1: bool = ascii_letter_62(c);
    if v1 {
        true
    } else {
        wide_word_109(c)
    }
}
fn method293(mut v0: Rc<UH3>, mut v1: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(c, v3) => {
                let mut c: i32 = c;
                let mut v3: Rc<UH3> = v3;
                let mut s: bool = if v1 {
                    true
                } else {
                    letter_point_294(c)
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn has_letter_292(mut v0: Rc<UH3>) -> bool {
    let mut s: bool = false;
    method293(v0, s)
}
fn hashtag_body_290(mut v0: i32, mut cps: Rc<UH3>) -> US12 {
    let mut f: Rc<dyn Fn(i32) -> bool> = closure28();
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut r_v4, mut r_v5): (Rc<UH3>, Rc<UH3>) = run_while_58(f, cps, acc);
    let mut v6: bool = has_letter_292(r_v4.clone());
    if v6 {
        let mut v7: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, r_v4));
        US12::US12_Some(v7, r_v5)
    } else {
        US12::US12_None
    }
}
fn hash_sign_295(mut v0: i32) -> bool {
    let mut v1: bool = v0 == 35i32;
    if v1 {
        true
    } else {
        let mut v2: bool = v0 == 65283i32;
        v2
    }
}
fn blocks_hashtag_296(mut c: i32) -> bool {
    let mut v1: bool = word_point_291(c);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c == 38i32;
        v2
    };
    if v3 {
        true
    } else {
        hash_sign_295(c)
    }
}
fn hashtag_at_289(mut prev: i32, mut v1: &Rc<UH3>) -> US12 {
    match &**v1 {
        UH3::UH3_Cons(c, rest) => {
            let mut c: i32 = *c;
            let mut rest: Rc<UH3> = rest.clone();
            let mut v4: bool = hash_sign_295(c);
            let mut v7: bool = if v4 {
                let mut v5: bool = blocks_hashtag_296(prev);
                let mut v6: bool = v5 == false;
                v6
            } else {
                false
            };
            if v7 {
                hashtag_body_290(c, rest)
            } else {
                US12::US12_None
            }
        }
        UH3::UH3_Nil => {
            US12::US12_None
        }
    }
}
fn handle_point_299(mut c: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c);
    if v1 {
        true
    } else {
        let mut v2: bool = c == 95i32;
        v2
    }
}
fn closure29() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        handle_point_299(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn at_sign_301(mut v0: i32) -> bool {
    let mut v1: bool = v0 == 64i32;
    if v1 {
        true
    } else {
        let mut v2: bool = v0 == 65312i32;
        v2
    }
}
fn handle_ends_300(mut c: i32) -> bool {
    let mut v1: bool = handle_point_299(c);
    let mut v2: bool = v1 == false;
    if v2 {
        let mut v3: bool = at_sign_301(c);
        let mut v4: bool = v3 == false;
        v4
    } else {
        false
    }
}
fn mention_body_298(mut v0: i32, mut cps: Rc<UH3>) -> US12 {
    let mut f: Rc<dyn Fn(i32) -> bool> = closure29();
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut r_v4, mut r_v5): (Rc<UH3>, Rc<UH3>) = run_while_58(f, cps, acc);
    let mut s: i32 = 0i32;
    let mut n: i32 = method97(r_v4.clone(), s);
    let mut v8: bool = n >= 1i32;
    let v10: bool = if v8 {
        let mut v9: bool = n <= 15i32;
        v9
    } else {
        false
    };
    let mut v13: bool = if v10 {
        let mut next: i32 = first_point_63(&r_v5);
        handle_ends_300(next)
    } else {
        false
    };
    if v13 {
        let mut v14: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, r_v4));
        US12::US12_Some(v14, r_v5)
    } else {
        US12::US12_None
    }
}
fn blocks_mention_302(mut c: i32) -> bool {
    let mut v1: bool = word_point_291(c);
    let mut v3: bool = if v1 {
        true
    } else {
        at_sign_301(c)
    };
    let mut v5: bool = if v3 {
        true
    } else {
        let mut v4: bool = c == 33i32;
        v4
    };
    let mut v7: bool = if v5 {
        true
    } else {
        let mut v6: bool = c == 35i32;
        v6
    };
    let mut v9: bool = if v7 {
        true
    } else {
        let mut v8: bool = c == 36i32;
        v8
    };
    let mut v11: bool = if v9 {
        true
    } else {
        let v10: bool = c == 37i32;
        v10
    };
    let mut v13: bool = if v11 {
        true
    } else {
        let mut v12: bool = c == 38i32;
        v12
    };
    if v13 {
        true
    } else {
        let mut v14: bool = c == 42i32;
        v14
    }
}
fn mention_at_297(mut prev: i32, mut v1: &Rc<UH3>) -> US12 {
    match &**v1 {
        UH3::UH3_Cons(c, rest) => {
            let mut c: i32 = *c;
            let mut rest: Rc<UH3> = rest.clone();
            let mut v4: bool = at_sign_301(c);
            let mut v7: bool = if v4 {
                let mut v5: bool = blocks_mention_302(prev);
                let mut v6: bool = v5 == false;
                v6
            } else {
                false
            };
            if v7 {
                mention_body_298(c, rest)
            } else {
                US12::US12_None
            }
        }
        UH3::UH3_Nil => {
            US12::US12_None
        }
    }
}
fn suffix_fits_307(mut v0: i32, mut v1: Rc<UH3>, mut p: &Rc<UH3>) -> bool {
    let mut s: i32 = 0i32;
    let mut m: i32 = method97(v1, s);
    let mut v5: bool = v0 == 46i32;
    let mut v7: bool = if v5 {
        true
    } else {
        let mut v6: bool = v0 == 95i32;
        v6
    };
    let mut v9: bool = if v7 {
        let mut v8: bool = m >= 1i32;
        v8
    } else {
        false
    };
    let mut v11: bool = if v9 {
        let v10: bool = m <= 2i32;
        v10
    } else {
        false
    };
    if v11 {
        let mut c: i32 = first_point_63(p);
        let mut v13: bool = word_point_291(c);
        let mut v14: bool = v13 == false;
        v14
    } else {
        false
    }
}
fn cashtag_suffix_306(mut v0: Rc<UH3>, mut d: i32, mut cps: Rc<UH3>, mut v3: Rc<UH3>) -> US12 {
    let mut f: Rc<dyn Fn(i32) -> bool> = closure14();
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut g_v6, mut g_v7): (Rc<UH3>, Rc<UH3>) = run_while_58(f, cps, acc);
    let mut v8: bool = suffix_fits_307(d, g_v6.clone(), &g_v7);
    if v8 {
        let mut s: Rc<UH3> = Rc::new(UH3::UH3_Cons(d, g_v6));
        let v10: Rc<UH3> = method197(v0, s);
        US12::US12_Some(v10, g_v7)
    } else {
        let mut v12: bool = word_point_291(d);
        if v12 {
            US12::US12_None
        } else {
            US12::US12_Some(v0, v3)
        }
    }
}
fn cashtag_end_305(mut head: Rc<UH3>, mut after: Rc<UH3>) -> US12 {
    match &*after {
        UH3::UH3_Cons(d, more) => {
            let mut d: i32 = *d;
            let mut more: Rc<UH3> = more.clone();
            cashtag_suffix_306(head, d, more, after)
        }
        UH3::UH3_Nil => {
            let mut v2: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
            US12::US12_Some(head, v2)
        }
    }
}
fn cashtag_body_304(mut v0: i32, mut cps: Rc<UH3>) -> US12 {
    let mut f: Rc<dyn Fn(i32) -> bool> = closure14();
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut r_v4, mut r_v5): (Rc<UH3>, Rc<UH3>) = run_while_58(f, cps, acc);
    let mut s: i32 = 0i32;
    let mut n: i32 = method97(r_v4.clone(), s);
    let mut v8: bool = n >= 1i32;
    let v10: bool = if v8 {
        let mut v9: bool = n <= 6i32;
        v9
    } else {
        false
    };
    if v10 {
        let mut head: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, r_v4));
        cashtag_end_305(head, r_v5)
    } else {
        US12::US12_None
    }
}
fn blocks_cashtag_308(mut c: i32) -> bool {
    let mut v1: bool = word_point_291(c);
    if v1 {
        true
    } else {
        let mut v2: bool = c == 36i32;
        v2
    }
}
fn cashtag_at_303(mut prev: i32, mut v1: &Rc<UH3>) -> US12 {
    match &**v1 {
        UH3::UH3_Cons(s, rest) => {
            let mut s: i32 = *s;
            let mut rest: Rc<UH3> = rest.clone();
            let mut v4: bool = s == 36i32;
            let mut v7: bool = if v4 {
                let mut v5: bool = blocks_cashtag_308(prev);
                let mut v6: bool = v5 == false;
                v6
            } else {
                false
            };
            if v7 {
                cashtag_body_304(s, rest)
            } else {
                US12::US12_None
            }
        }
        UH3::UH3_Nil => {
            US12::US12_None
        }
    }
}
fn first_mark_288(mut prev: i32, mut cps: &Rc<UH3>) -> US15 {
    let mut v2: US12 = hashtag_at_289(prev, cps);
    let mut v3: US12 = mention_at_297(prev, cps);
    let mut v4: US12 = cashtag_at_303(prev, cps);
    match v2 {
        US12::US12_None => {
            match v3 {
                US12::US12_None => {
                    match v4 {
                        US12::US12_None => {
                            US15::US15_None
                        }
                        US12::US12_Some(c_v13, c_v14) => {
                            let c_v13: Rc<UH3> = c_v13;
                            let c_v14: Rc<UH3> = c_v14;
                            let mut v15: US9 = US9::US9_Cashtag;
                            US15::US15_Some(v15, c_v13, c_v14)
                        }
                    }
                }
                US12::US12_Some(m_v9, m_v10) => {
                    let m_v9: Rc<UH3> = m_v9;
                    let m_v10: Rc<UH3> = m_v10;
                    let mut v11: US9 = US9::US9_Mention;
                    US15::US15_Some(v11, m_v9, m_v10)
                }
            }
        }
        US12::US12_Some(h_v5, h_v6) => {
            let h_v5: Rc<UH3> = h_v5;
            let h_v6: Rc<UH3> = h_v6;
            let mut v7: US9 = US9::US9_Hashtag;
            US15::US15_Some(v7, h_v5, h_v6)
        }
    }
}
fn marked_309(mut v0: i32, mut v1: i32, mut v2: US9, mut p: Rc<UH3>) -> (US9, i32, i32, Rc<str>) {
    let mut v4: i32 = v1.wrapping_add(1i32);
    let mut v5: Rc<str> = written_of_65(p);
    (v2, v0, v4, v5)
}
fn mark_step_287(mut row: i32, mut prev: i32, mut at: i32, mut d: i32, mut v4: Rc<UH3>, mut cps: &Rc<UH3>, mut v6: Rc<UH9>) -> (i32, i32, Rc<UH3>, Rc<UH9>) {
    let mut v7: US15 = first_mark_288(prev, cps);
    match v7 {
        US15::US15_None => {
            let mut v20: i32 = at.wrapping_add(1i32);
            (d, v20, v4, v6)
        }
        US15::US15_Some(m, p, v10) => {
            let mut m: US9 = m;
            let mut p: Rc<UH3> = p;
            let v10: Rc<UH3> = v10;
            let mut v11: i32 = last_point_112(p.clone(), d);
            let mut s: i32 = 0i32;
            let mut v13: i32 = method97(p.clone(), s);
            let mut v14: i32 = at.wrapping_add(v13);
            let (mut v15, mut v16, mut v17, mut v18): (US9, i32, i32, Rc<str>) = marked_309(row, at, m, p);
            let v19: Rc<UH9> = Rc::new(UH9::UH9_Cons(v15, v16, v17, v18, v6));
            (v11, v14, v10, v19)
        }
    }
}
fn scan_marks_286(mut row: i32, mut prev_v1: i32, mut at_v2: i32, mut cps_v3: Rc<UH3>, mut acc_v4: Rc<UH9>) -> Rc<UH9> {
    loop {
        match &*cps_v3 {
            UH3::UH3_Cons(c, rest) => {
                let mut c: i32 = *c;
                let mut rest: Rc<UH3> = rest.clone();
                let (mut prev_v7, mut at_v8, mut cps_v9, mut acc_v10): (i32, i32, Rc<UH3>, Rc<UH9>) = mark_step_287(row, prev_v1, at_v2, c, rest, &cps_v3, acc_v4);
                (prev_v1, at_v2, cps_v3, acc_v4) = (prev_v7, at_v8, cps_v9, acc_v10);
                continue;
            }
            UH3::UH3_Nil => {
                return acc_v4;
            }
        }
    }
}
fn marks_of_285(mut row: i32, mut cps: Rc<UH3>) -> Rc<UH9> {
    let mut prev: i32 = -1i32;
    let mut at: i32 = 0i32;
    let mut acc: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH9> = scan_marks_286(row, prev, at, cps, acc);
    let mut s: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    method273(v5, s)
}
fn link_rewrite_312(mut v0: i32, mut v1: Rc<str>, mut v2: i32) -> (US9, i32, i32, Rc<str>) {
    let mut v3: i32 = v2.wrapping_add(1i32);
    let mut v4: US9 = US9::US9_Autolink;
    (v4, v0, v3, v1)
}
fn method311(mut v0: i32, mut v1: Rc<UH6>, mut s: Rc<UH9>) -> Rc<UH9> {
    match Rc::unwrap_or_clone(v1) {
        UH6::UH6_Cons(v3, v4, v5) => {
            let mut v3: i32 = v3;
            let mut v4: Rc<str> = v4;
            let mut v5: Rc<UH6> = v5;
            let mut v6: Rc<UH9> = method311(v0, v5, s);
            let (mut v7, mut v8, mut v9, mut v10): (US9, i32, i32, Rc<str>) = link_rewrite_312(v0, v4, v3);
            Rc::new(UH9::UH9_Cons(v7, v8, v9, v10, v6))
        }
        UH6::UH6_Nil => {
            s
        }
    }
}
fn method313(mut v0: Rc<UH6>, mut v1: Rc<UH6>) -> Rc<UH6> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH6::UH6_Cons(v2, v3, v4) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH6> = v4;
                let mut s: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2, v3, v1));
                (v0, v1) = (v4, s);
                continue;
            }
            UH6::UH6_Nil => {
                return v1;
            }
        }
    }
}
fn links_of_310(mut tlds: US4, mut row: i32, mut cps: Rc<UH3>) -> Rc<UH9> {
    let (mut v3, mut v4, mut v5): (i32, i32, Rc<UH6>) = links_in_88(tlds, cps);
    let s_v6: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH6> = method313(v5, s_v6);
    let s_v8: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    method311(row, v7, s_v8)
}
fn line_rewrites_274(mut tlds: US4, mut row: i32, mut backend_v2: Rc<str>) -> Rc<UH9> {
    let backend_v3: Rc<Vec<char>> = Rc::new((&*backend_v2).chars().collect());
    let backend_v4: Rc<Vec<char>> = Rc::new((backend_v3).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v5: usize = (backend_v4).len();
    let mut x: i32 = ((backend_v5) as i32);
    let mut i: i32 = 0i32;
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut cps: Rc<UH3> = method56(backend_v4, x, i, acc);
    let mut first: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>> = closure26();
    let mut v11: Rc<UH9> = marks_of_285(row, cps.clone());
    let mut s: Rc<UH9> = links_of_310(tlds, row, cps);
    let mut l: Rc<UH9> = method279(v11, s);
    sorted_by_275(first, l)
}
fn rewrites_from_272(mut tlds: US4, mut row_v1: i32, mut v2: Rc<UH0>, mut s_v3: Rc<UH9>) -> Rc<UH9> {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH0::UH0_Cons(line, lines) => {
                let mut line: Rc<str> = line;
                let mut lines: Rc<UH0> = lines;
                let row_v8: i32 = row_v1.wrapping_add(1i32);
                let mut v9: Rc<UH9> = line_rewrites_274(tlds.clone(), row_v1, line);
                let s_v10: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                let mut v11: Rc<UH9> = method273(v9, s_v10);
                let mut acc: Rc<UH9> = method279(v11, s_v3);
                (row_v1, v2, s_v3) = (row_v8, lines, acc);
                continue;
            }
            UH0::UH0_Nil => {
                let s_v4: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                return method273(s_v3, s_v4);
            }
        }
    }
}
fn rewrites_269(mut tlds: US4, mut source: Rc<str>) -> Rc<UH4> {
    let mut row: i32 = 1i32;
    let mut lines: Rc<UH0> = source_lines_253(source);
    let mut acc: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH9> = rewrites_from_272(tlds, row, lines, acc);
    let mut s: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    method270(v5, s)
}
fn file_findings_74(mut tlds: US4, mut v1: bool, mut nominals: Rc<UH0>, mut source: Rc<str>) -> Rc<UH4> {
    let mut over: Rc<UH4> = if v1 {
        ruled_over_76(tlds.clone(), nominals, source.clone())
    } else {
        over_budget_264(tlds.clone(), source.clone())
    };
    let mut v7: Rc<UH4> = rewrites_269(tlds, source);
    method75(v7, over)
}
fn mark_name_316(mut body: US9) -> Rc<str> {
    ;
    ;
    ;
    ;
    let mut v1: bool = match &body {
        US9::US9_Hashtag => {
            true
        }
        _ => {
            false
        }
    };
    let mut v5: US0 = if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Hashtag"); } LIT.with(|lit| lit.clone()) };
        US0::US0_Some(v2)
    } else {
        US0::US0_None
    };
    let v37: US0 = match v5 {
        US0::US0_None => {
            let mut v8: bool = match &body {
                US9::US9_Mention => {
                    true
                }
                _ => {
                    false
                }
            };
            let mut v12: US0 = if v8 {
                let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Mention"); } LIT.with(|lit| lit.clone()) };
                US0::US0_Some(v9)
            } else {
                US0::US0_None
            };
            match v12 {
                US0::US0_None => {
                    let mut v15: bool = match &body {
                        US9::US9_Cashtag => {
                            true
                        }
                        _ => {
                            false
                        }
                    };
                    let v19: US0 = if v15 {
                        let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Cashtag"); } LIT.with(|lit| lit.clone()) };
                        US0::US0_Some(v16)
                    } else {
                        US0::US0_None
                    };
                    match v19 {
                        US0::US0_None => {
                            let v22: bool = match body {
                                US9::US9_Autolink => {
                                    true
                                }
                                _ => {
                                    false
                                }
                            };
                            let mut v26: US0 = if v22 {
                                let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Autolink"); } LIT.with(|lit| lit.clone()) };
                                US0::US0_Some(v23)
                            } else {
                                US0::US0_None
                            };
                            match v26 {
                                US0::US0_None => {
                                    US0::US0_None
                                }
                                US0::US0_Some(y_v27) => {
                                    let y_v27: Rc<str> = y_v27;
                                    US0::US0_Some(y_v27)
                                }
                            }
                        }
                        US0::US0_Some(y_v20) => {
                            let y_v20: Rc<str> = y_v20;
                            US0::US0_Some(y_v20)
                        }
                    }
                }
                US0::US0_Some(y_v13) => {
                    let y_v13: Rc<str> = y_v13;
                    US0::US0_Some(y_v13)
                }
            }
        }
        US0::US0_Some(y_v6) => {
            let y_v6: Rc<str> = y_v6;
            US0::US0_Some(y_v6)
        }
    };
    let mut backend: Rc<str> = match v37 {
        US0::US0_None => {
            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Option does not have a value."); } LIT.with(|lit| lit.clone()) }))
        }
        US0::US0_Some(x) => {
            let mut x: Rc<str> = x;
            x
        }
    };
    let v42: Rc<str> = Rc::<str>::from(backend.to_lowercase());
    v42
}
fn finding_kind_315(mut v0: US5) -> Rc<str> {
    match v0 {
        US5::US5_BudgetFinding(_) => {
            let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("over_budget"); } LIT.with(|lit| lit.clone()) };
            v9
        }
        US5::US5_RewriteFinding(v1) => {
            let mut v1: US8 = v1;
            match v1 {
                US8::US8_Rewritten(r_v2, _, _, _) => {
                    let r_v2: US9 = r_v2;
                    mark_name_316(r_v2)
                }
            }
        }
        US5::US5_RuledFinding(_) => {
            let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("over_budget"); } LIT.with(|lit| lit.clone()) };
            v11
        }
    }
}
fn located_319(mut a_v0: Rc<str>, mut x_v1: i32, mut x_v2: i32) -> Rc<str> {
    let b_v4: Rc<str> = format_real_247(x_v1);
    let b_v7: Rc<str> = format_real_247(x_v2);
    let mut v8: Rc<str> = string_concat(&[&*a_v0, ":", &*b_v4, ":", &*b_v7]);
    v8
}
fn over_line_318(mut path: Rc<str>, mut line: i32, mut v2: i32, mut v3: i32, mut b_v4: Rc<str>) -> Rc<str> {
    let x_v5: i32 = weight_value_86(v2);
    let b_v6: Rc<str> = format_real_247(x_v5);
    let x_v9: i32 = weight_value_86(v3);
    let b_v10: Rc<str> = format_real_247(x_v9);
    let mut column: i32 = 1i32;
    let a_v13: Rc<str> = located_319(path, line, column);
    let v18: Rc<str> = string_concat(&[&*a_v13, ": over_budget: weight ", &*b_v6, " > ", &*b_v10, " (", &*b_v4, ")"]);
    v18
}
fn autolink_hint_322() -> Rc<str> {
    let mut x: i32 = link_weight_126();
    let mut b: Rc<str> = format_real_247(x);
    let mut v3: Rc<str> = string_concat(&["a renderer shortens what looks like a domain to a ", &*b, "-character link"]);
    v3
}
fn mark_hint_321(mut v0: US9) -> Rc<str> {
    match v0 {
        US9::US9_Autolink => {
            autolink_hint_322()
        }
        US9::US9_Cashtag => {
            let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("a renderer turns '$' before letters into a cashtag link"); } LIT.with(|lit| lit.clone()) };
            v3
        }
        US9::US9_Hashtag => {
            let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("a renderer turns '#' before a letter into a hashtag link"); } LIT.with(|lit| lit.clone()) };
            v1
        }
        US9::US9_Mention => {
            let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("a renderer turns '@' before a name into a mention"); } LIT.with(|lit| lit.clone()) };
            v2
        }
    }
}
fn rewrite_line_320(mut path: Rc<str>, mut m: US9, mut line: i32, mut column: i32, mut b_v4: Rc<str>) -> Rc<str> {
    let a_v5: Rc<str> = located_319(path, line, column);
    let b_v7: Rc<str> = mark_name_316(m.clone());
    let b_v12: Rc<str> = mark_hint_321(m);
    let mut v14: Rc<str> = string_concat(&[&*a_v5, ": ", &*b_v7, ": ", &*b_v4, " (", &*b_v12, ")"]);
    v14
}
fn budget_hint_323() -> Rc<str> {
    let mut x: i32 = link_weight_126();
    let mut b: Rc<str> = format_real_247(x);
    let mut v3: Rc<str> = string_concat(&["a cell holds 280 weighted characters (CJK and emoji weigh 2, links ", &*b, "), less the cell header; split this definition (check bar: granular excess <= baseline)"]);
    v3
}
fn ruled_hint_324() -> Rc<str> {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("measured with the GRANULAR rules (a one-line-arm match counts its longest arm, the header is excluded, a literal-only template counts its heaviest piece, type declarations and pure literals weigh 0, declared :! nominals count as constructors); split this body (check bar: granular excess <= baseline)"); } LIT.with(|lit| lit.clone()) };
    v0
}
fn finding_line_317(mut path: Rc<str>, mut v1: US5) -> Rc<str> {
    match v1 {
        US5::US5_BudgetFinding(v9) => {
            let mut v9: US6 = v9;
            match v9 {
                US6::US6_OverBudget(o_v10, o_v11, o_v12) => {
                    let o_v10: i32 = o_v10;
                    let o_v11: i32 = o_v11;
                    let o_v12: i32 = o_v12;
                    let hint_v13: Rc<str> = budget_hint_323();
                    over_line_318(path, o_v10, o_v11, o_v12, hint_v13)
                }
            }
        }
        US5::US5_RewriteFinding(v2) => {
            let mut v2: US8 = v2;
            match v2 {
                US8::US8_Rewritten(r_v3, r_v4, r_v5, r_v6) => {
                    let r_v3: US9 = r_v3;
                    let r_v4: i32 = r_v4;
                    let r_v5: i32 = r_v5;
                    let r_v6: Rc<str> = r_v6;
                    rewrite_line_320(path, r_v3, r_v4, r_v5, r_v6)
                }
            }
        }
        US5::US5_RuledFinding(v16) => {
            let v16: US7 = v16;
            match v16 {
                US7::US7_OverRuled(o_v17, o_v18, o_v19) => {
                    let o_v17: i32 = o_v17;
                    let o_v18: i32 = o_v18;
                    let o_v19: i32 = o_v19;
                    let hint_v20: Rc<str> = ruled_hint_324();
                    over_line_318(path, o_v17, o_v18, o_v19, hint_v20)
                }
            }
        }
    }
}
fn method314(mut path: Rc<str>, mut v1: Rc<UH4>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v1) {
        UH4::UH4_Cons(f, v4) => {
            let mut f: US5 = f;
            let mut v4: Rc<UH4> = v4;
            let mut v5: Rc<UH0> = method314(path.clone(), v4, s);
            let a_v6: Rc<str> = finding_kind_315(f.clone());
            let mut b: Rc<str> = finding_line_317(path, f);
            let mut v9: Rc<str> = string_concat(&[&*a_v6, "\t", &*b]);
            Rc::new(UH0::UH0_Cons(v9, v5))
        }
        UH4::UH4_Nil => {
            s
        }
    }
}
fn findings_rows_72(mut tlds: US4, mut granular: bool, mut text: Rc<str>, mut v3: Rc<str>, mut source: Rc<str>) -> Rc<str> {
    let mut nominals: Rc<UH0> = wire_list_73(text);
    let mut v6: Rc<UH4> = file_findings_74(tlds, granular, nominals, source);
    let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut backend_v8: Rc<UH0> = method314(v3, v6, s_v7);
    let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v10: i32 = 0i32;
    let mut v11: i32 = method26(acc.clone(), backend_v8, s_v10);
    let backend_v12: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
    let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v12).as_ref().clone());
    let mut v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v15: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v14));
    v15
}
fn file_rows_41(mut granular: bool, mut backend_v1: Rc<str>) -> Rc<UH2> {
    let mut v3: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v1);
    let mut v5: Vec<u8> = v3.unwrap();
    let bytes_v6: Vec<u8> = method44(v5);
    let mut v8: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes_v6);
    let backend_v10: std::string::String = v8.unwrap();
    let mut source: Rc<str> = Rc::<str>::from(String::as_str(&backend_v10));
    let mut nominals: Rc<str> = if granular {
        nominals_of_45(backend_v1.clone(), source.clone())
    } else {
        let mut v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v14
    };
    let mut tlds: US4 = US4::US4_Iana;
    let text_v17: Rc<str> = findings_rows_72(tlds, granular, nominals, backend_v1, source);
    let v18: Rc<UH0> = lines_of_47(text_v17);
    let mut s: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    method42(v18, s)
}
fn method39(mut v0: bool, mut v1: Rc<UH0>, mut s_v2: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v1) {
        UH0::UH0_Cons(path, v4) => {
            let mut path: Rc<str> = path;
            let mut v4: Rc<UH0> = v4;
            let s_v5: Rc<UH2> = method39(v0, v4, s_v2);
            let mut v6: Rc<UH2> = file_rows_41(v0, path);
            method40(v6, s_v5)
        }
        UH0::UH0_Nil => {
            s_v2
        }
    }
}
fn method325(mut v0: Rc<UH2>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(_, backend, v3) => {
                let mut backend: Rc<str> = backend;
                let mut v3: Rc<UH2> = v3;
                println!("{}", backend);
                v0 = v3;
                continue;
            }
            UH2::UH2_Nil => {
                return ();
            }
        }
        return ();
    }
}
fn method326(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(_, v3) => {
                let mut v3: Rc<UH0> = v3;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn kinds_329() -> Rc<UH0> {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("autolink"); } LIT.with(|lit| lit.clone()) };
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("cashtag"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("hashtag"); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("mention"); } LIT.with(|lit| lit.clone()) };
    let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("over_budget"); } LIT.with(|lit| lit.clone()) };
    let mut v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v6: Rc<UH0> = Rc::new(UH0::UH0_Cons(v4, v5));
    let mut v7: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v6));
    let mut v8: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v7));
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v1, v8));
    Rc::new(UH0::UH0_Cons(v0, v9))
}
fn method332(mut v0: Rc<str>, mut v1: Rc<UH2>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH2::UH2_Cons(v3, _, v5) => {
                let mut v3: Rc<str> = v3;
                let mut v5: Rc<UH2> = v5;
                let mut v6: bool = &*v3 == &*v0;
                let mut s: i32 = if v6 {
                    let mut v7: i32 = v2.wrapping_add(1i32);
                    v7
                } else {
                    v2
                };
                (v1, v2) = (v5, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v2;
            }
        }
    }
}
fn count_of_331(mut v0: Rc<str>, mut v1: Rc<UH2>) -> i32 {
    let mut s: i32 = 0i32;
    method332(v0, v1, s)
}
fn method330(mut rows: Rc<UH2>, mut v1: Rc<UH0>, mut s: Rc<UH11>) -> Rc<UH11> {
    match Rc::unwrap_or_clone(v1) {
        UH0::UH0_Cons(kind, v4) => {
            let mut kind: Rc<str> = kind;
            let mut v4: Rc<UH0> = v4;
            let mut v5: Rc<UH11> = method330(rows.clone(), v4, s);
            let mut v6: i32 = count_of_331(kind.clone(), rows);
            Rc::new(UH11::UH11_Cons(kind, v6, v5))
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn method333(mut v0: Rc<UH11>, mut s: Rc<UH11>) -> Rc<UH11> {
    match Rc::unwrap_or_clone(v0) {
        UH11::UH11_Cons(v2, v3, v4) => {
            let mut v2: Rc<str> = v2;
            let mut v3: i32 = v3;
            let mut v4: Rc<UH11> = v4;
            let mut v5: Rc<UH11> = method333(v4, s);
            let mut v6: bool = v3 > 0i32;
            if v6 {
                Rc::new(UH11::UH11_Cons(v2, v3, v5))
            } else {
                v5
            }
        }
        UH11::UH11_Nil => {
            s
        }
    }
}
fn method334(mut v0: Rc<UH11>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH11::UH11_Cons(a_v2, x, v4) => {
            let a_v2: Rc<str> = a_v2;
            let mut x: i32 = x;
            let mut v4: Rc<UH11> = v4;
            let mut v5: Rc<UH0> = method334(v4, s);
            let mut b: Rc<str> = format_real_247(x);
            let mut v8: Rc<str> = string_concat(&[&*a_v2, " ", &*b]);
            Rc::new(UH0::UH0_Cons(v8, v5))
        }
        UH11::UH11_Nil => {
            s
        }
    }
}
fn by_kind_328(mut v0: Rc<UH2>) -> Rc<str> {
    let mut v1: Rc<UH0> = kinds_329();
    let s_v2: Rc<UH11> = { thread_local!{ static CASE: Rc<UH11> = Rc::new(UH11::UH11_Nil); } CASE.with(|case| case.clone()) };
    let mut v3: Rc<UH11> = method330(v0, v1, s_v2);
    let s_v4: Rc<UH11> = { thread_local!{ static CASE: Rc<UH11> = Rc::new(UH11::UH11_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH11> = method333(v3, s_v4);
    let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let backend_v7: Rc<UH0> = method334(v5, s_v6);
    let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let mut s_v9: i32 = 0i32;
    let v10: i32 = method26(acc.clone(), backend_v7, s_v9);
    let backend_v11: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
    let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v11).as_ref().clone());
    let mut v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(", "); } LIT.with(|lit| lit.clone()) };
    let mut v14: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v13));
    v14
}
fn method335(mut v0: Rc<UH2>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(_, _, v4) => {
                let mut v4: Rc<UH2> = v4;
                let mut s: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v4, s);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn report_line_327(mut rows: Rc<UH2>, mut x: i32) -> Rc<str> {
    let mut kinds: Rc<str> = by_kind_328(rows.clone());
    let mut s: i32 = 0i32;
    let mut found: i32 = method335(rows, s);
    let b_v5: Rc<str> = format_real_247(found);
    let b_v8: Rc<str> = format_real_247(x);
    let a_v10: Rc<str> = string_concat(&["cell-budget report: ", &*b_v5, " finding(s) in ", &*b_v8, " file(s)"]);
    let mut v11: bool = &*kinds == "";
    let b_v15: Rc<str> = if v11 {
        let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v12
    } else {
        let mut v14: Rc<str> = string_concat(&[" (", &*kinds, ")"]);
        v14
    };
    let v16: Rc<str> = string_concat(&[&*a_v10, &*b_v15]);
    v16
}
fn method340(mut v0: Rc<UH12>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH12::UH12_Cons(body, _, v4, v5) => {
                let mut body: US16 = body;
                let mut v4: i32 = v4;
                let mut v5: Rc<UH12> = v5;
                let mut v6: bool = match body {
                    US16::US16_CodeKind => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let mut s: i32 = if v6 {
                    let mut v7: i32 = v1.wrapping_add(v4);
                    v7
                } else {
                    v1
                };
                (v0, v1) = (v5, s);
                continue;
            }
            UH12::UH12_Nil => {
                return v1;
            }
        }
    }
}
fn code_excess_339(mut v0: Rc<UH12>) -> i32 {
    let mut s: i32 = 0i32;
    method340(v0, s)
}
fn method342(mut body_v0: US16, mut v1: Rc<UH12>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH12::UH12_Cons(body_v3, _, _, v6) => {
                let body_v3: US16 = body_v3;
                let mut v6: Rc<UH12> = v6;
                let mut v7: bool = match (&body_v3, &body_v0) {
                    (US16::US16_CodeKind, US16::US16_CodeKind) => {
                        true
                    }
                    (US16::US16_DataKind, US16::US16_DataKind) => {
                        true
                    }
                    (US16::US16_TemplateKind, US16::US16_TemplateKind) => {
                        true
                    }
                    (US16::US16_TestKind, US16::US16_TestKind) => {
                        true
                    }
                    (US16::US16_TypeKind, US16::US16_TypeKind) => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let mut s: i32 = if v7 {
                    let mut v8: i32 = v2.wrapping_add(1i32);
                    v8
                } else {
                    v2
                };
                (v1, v2) = (v6, s);
                continue;
            }
            UH12::UH12_Nil => {
                return v2;
            }
        }
    }
}
fn count_kind_341(mut v0: Rc<UH12>, mut v1: US16) -> i32 {
    let mut s: i32 = 0i32;
    method342(v1, v0, s)
}
fn method344(mut v0: Rc<UH12>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH12::UH12_Cons(body, v3, _, v5) => {
                let mut body: US16 = body;
                let mut v3: bool = v3;
                let mut v5: Rc<UH12> = v5;
                let mut v6: bool = match body {
                    US16::US16_CodeKind => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let mut v7: bool = v6 && v3;
                let mut s: i32 = if v7 {
                    let mut v8: i32 = v1.wrapping_add(1i32);
                    v8
                } else {
                    v1
                };
                (v0, v1) = (v5, s);
                continue;
            }
            UH12::UH12_Nil => {
                return v1;
            }
        }
    }
}
fn count_over_code_343(mut v0: Rc<UH12>) -> i32 {
    let mut s: i32 = 0i32;
    method344(v0, s)
}
fn tenths_text_346(mut v0: i32, mut v1: i32) -> Rc<str> {
    let mut v2: bool = v1 < 1i32;
    let mut c: i32 = if v2 {
        1i32
    } else {
        v1
    };
    let mut v4: i32 = v0.wrapping_mul(2000i32);
    let mut v5: i32 = v4.wrapping_add(c);
    let mut v6: i32 = 2i32.wrapping_mul(c);
    let mut tenths: i32 = v5.wrapping_div(v6);
    let x_v8: i32 = tenths.wrapping_div(10i32);
    let a_v9: Rc<str> = format_real_247(x_v8);
    let x_v11: i32 = tenths.wrapping_rem(10i32);
    let mut b: Rc<str> = format_real_247(x_v11);
    let mut v13: Rc<str> = string_concat(&[&*a_v9, ".", &*b]);
    v13
}
fn code_text_345(mut x_v0: i32, mut x_v1: i32) -> Rc<str> {
    let b_v2: Rc<str> = format_real_247(x_v0);
    let b_v5: Rc<str> = format_real_247(x_v1);
    let b_v8: Rc<str> = tenths_text_346(x_v1, x_v0);
    let v10: Rc<str> = string_concat(&["cell-budget granular: code ", &*b_v2, " (over ", &*b_v5, ", ", &*b_v8, "%), "]);
    v10
}
fn data_kinds_text_347(mut rows: Rc<UH12>) -> Rc<str> {
    let k_v1: US16 = US16::US16_DataKind;
    let x_v2: i32 = count_kind_341(rows.clone(), k_v1);
    let b_v3: Rc<str> = format_real_247(x_v2);
    let k_v6: US16 = US16::US16_TemplateKind;
    let x_v7: i32 = count_kind_341(rows, k_v6);
    let b_v8: Rc<str> = format_real_247(x_v7);
    let mut v9: Rc<str> = string_concat(&["data ", &*b_v3, ", template ", &*b_v8]);
    v9
}
fn type_kinds_text_348(mut rows: Rc<UH12>) -> Rc<str> {
    let k_v1: US16 = US16::US16_TypeKind;
    let x_v2: i32 = count_kind_341(rows.clone(), k_v1);
    let b_v3: Rc<str> = format_real_247(x_v2);
    let k_v6: US16 = US16::US16_TestKind;
    let x_v7: i32 = count_kind_341(rows, k_v6);
    let b_v8: Rc<str> = format_real_247(x_v7);
    let mut v9: Rc<str> = string_concat(&[", type ", &*b_v3, ", test ", &*b_v8]);
    v9
}
fn kinds_line_338(mut rows: Rc<UH12>) -> Rc<str> {
    let mut x: i32 = code_excess_339(rows.clone());
    let b_v2: Rc<str> = format_real_247(x);
    let mut k: US16 = US16::US16_CodeKind;
    let mut code: i32 = count_kind_341(rows.clone(), k);
    let mut over: i32 = count_over_code_343(rows.clone());
    let a_v8: Rc<str> = code_text_345(code, over);
    let b_v9: Rc<str> = data_kinds_text_347(rows.clone());
    let b_v11: Rc<str> = type_kinds_text_348(rows);
    let mut v13: Rc<str> = string_concat(&[&*a_v8, &*b_v9, &*b_v11, ", excess ", &*b_v2, " (gated)"]);
    v13
}
fn method349(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method349(v3, s);
            let mut v5: bool = &*v2 != "";
            if v5 {
                Rc::new(UH0::UH0_Cons(v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn kind_named_353(mut v0: Rc<str>) -> US16 {
    let mut v1: bool = &*v0 == "data";
    if v1 {
        US16::US16_DataKind
    } else {
        let mut v3: bool = &*v0 == "template";
        if v3 {
            US16::US16_TemplateKind
        } else {
            let mut v5: bool = &*v0 == "type";
            if v5 {
                US16::US16_TypeKind
            } else {
                let mut v7: bool = &*v0 == "test";
                if v7 {
                    US16::US16_TestKind
                } else {
                    US16::US16_CodeKind
                }
            }
        }
    }
}
fn row_of_352(mut s: Rc<str>, mut v1: Rc<str>, mut v2: i32) -> (US16, bool, i32) {
    let mut v3: US16 = kind_named_353(s);
    let mut v4: bool = &*v1 == "1";
    (v3, v4, v2)
}
fn method355(mut v0: Rc<UH3>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, v3) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<UH3> = v3;
                let mut v4: bool = v2 >= 48i32;
                let mut v6: bool = if v4 {
                    let mut v5: bool = v2 <= 57i32;
                    v5
                } else {
                    false
                };
                let mut s: i32 = if v6 {
                    let mut v7: i32 = v1.wrapping_mul(10i32);
                    let mut v8: i32 = v2.wrapping_sub(48i32);
                    let mut v9: i32 = v7.wrapping_add(v8);
                    v9
                } else {
                    v1
                };
                (v0, v1) = (v3, s);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn digits_value_354(mut backend_v0: Rc<str>) -> i32 {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let mut x: i32 = ((backend_v3) as i32);
    let mut i: i32 = 0i32;
    let mut acc: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x, i, acc);
    let mut s: i32 = 0i32;
    method355(v7, s)
}
fn kind_row_of_351(mut s_v0: Rc<str>) -> (US16, bool, i32) {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator, s_v0);
    let (mut v34, mut v35, mut v36): (US16, bool, i32) = match Rc::unwrap_or_clone(v2) {
        UH0::UH0_Cons(name_v3, v4) => {
            let name_v3: Rc<str> = name_v3;
            let mut v4: Rc<UH0> = v4;
            match Rc::unwrap_or_clone(v4) {
                UH0::UH0_Cons(flag_v5, v6) => {
                    let flag_v5: Rc<str> = flag_v5;
                    let mut v6: Rc<UH0> = v6;
                    match Rc::unwrap_or_clone(v6) {
                        UH0::UH0_Cons(s_v7, _) => {
                            let s_v7: Rc<str> = s_v7;
                            let excess_v9: i32 = digits_value_354(s_v7);
                            row_of_352(name_v3, flag_v5, excess_v9)
                        }
                        _ => {
                            let excess_v13: i32 = 0i32;
                            let (mut v14, mut v15, mut v16): (US16, bool, i32) = row_of_352(name_v3, flag_v5, excess_v13);
                            (v14, v15, v16)
                        }
                    }
                }
                _ => {
                    let flag_v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("0"); } LIT.with(|lit| lit.clone()) };
                    let excess_v21: i32 = 0i32;
                    let (mut v22, mut v23, mut v24): (US16, bool, i32) = row_of_352(name_v3, flag_v20, excess_v21);
                    (v22, v23, v24)
                }
            }
        }
        _ => {
            let name_v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("code"); } LIT.with(|lit| lit.clone()) };
            let flag_v29: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("0"); } LIT.with(|lit| lit.clone()) };
            let excess_v30: i32 = 0i32;
            let (mut v31, mut v32, mut v33): (US16, bool, i32) = row_of_352(name_v28, flag_v29, excess_v30);
            (v31, v32, v33)
        }
    };
    (v34, v35, v36)
}
fn method350(mut v0: Rc<UH0>, mut s: Rc<UH12>) -> Rc<UH12> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(line, v3) => {
            let mut line: Rc<str> = line;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH12> = method350(v3, s);
            let (mut v5, mut v6, mut v7): (US16, bool, i32) = kind_row_of_351(line);
            Rc::new(UH12::UH12_Cons(v5, v6, v7, v4))
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn kinds_line_of_rows_337(mut s_v0: Rc<str>) -> Rc<str> {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = method349(v2, s_v3);
    let s_v5: Rc<UH12> = { thread_local!{ static CASE: Rc<UH12> = Rc::new(UH12::UH12_Nil); } CASE.with(|case| case.clone()) };
    let mut rows: Rc<UH12> = method350(v4, s_v5);
    kinds_line_338(rows)
}
fn method361(mut v0: Rc<UH12>, mut v1: Rc<UH12>) -> Rc<UH12> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH12::UH12_Cons(v2, v3, v4, v5) => {
                let mut v2: US16 = v2;
                let mut v3: bool = v3;
                let mut v4: i32 = v4;
                let mut v5: Rc<UH12> = v5;
                let mut s: Rc<UH12> = Rc::new(UH12::UH12_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s);
                continue;
            }
            UH12::UH12_Nil => {
                return v1;
            }
        }
    }
}
fn body_kind_365(mut nominals: Rc<UH0>, mut ls: Rc<UH0>) -> US16 {
    let mut text: Rc<str> = joined_lines_174(ls.clone());
    let mut v3: bool = data_literal_188(nominals.clone(), text.clone());
    let mut v5: bool = if v3 {
        true
    } else {
        structural_211(nominals, ls, text.clone())
    };
    if v5 {
        US16::US16_DataKind
    } else {
        let mut v7: bool = template_220(text);
        if v7 {
            US16::US16_TemplateKind
        } else {
            US16::US16_CodeKind
        }
    }
}
fn header_kind_364(mut nominals: Rc<UH0>, mut lines: &Rc<UH0>) -> US16 {
    let mut v2: US14 = split_header_223(lines);
    match v2 {
        US14::US14_Body(body) => {
            let mut body: Rc<UH0> = body;
            body_kind_365(nominals, body)
        }
        US14::US14_NoHeader => {
            US16::US16_CodeKind
        }
    }
}
fn test_or_type_366(mut s: Rc<str>) -> US17 {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///>"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":#"); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3));
    let prefixes_v5: Rc<UH0> = Rc::new(UH0::UH0_Cons(v1, v4));
    let mut v6: bool = starts_with_any_204(prefixes_v5, s.clone());
    if v6 {
        let mut v7: US16 = US16::US16_TestKind;
        US17::US17_Some(v7)
    } else {
        let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":|"); } LIT.with(|lit| lit.clone()) };
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":=="); } LIT.with(|lit| lit.clone()) };
        let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":!"); } LIT.with(|lit| lit.clone()) };
        let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("type "); } LIT.with(|lit| lit.clone()) };
        let mut v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("union "); } LIT.with(|lit| lit.clone()) };
        let mut v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("nominal "); } LIT.with(|lit| lit.clone()) };
        let mut v15: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v16: Rc<UH0> = Rc::new(UH0::UH0_Cons(v14, v15));
        let v17: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v16));
        let v18: Rc<UH0> = Rc::new(UH0::UH0_Cons(v12, v17));
        let v19: Rc<UH0> = Rc::new(UH0::UH0_Cons(v11, v18));
        let mut v20: Rc<UH0> = Rc::new(UH0::UH0_Cons(v10, v19));
        let prefixes_v21: Rc<UH0> = Rc::new(UH0::UH0_Cons(v9, v20));
        let v22: bool = starts_with_any_204(prefixes_v21, s);
        if v22 {
            let v23: US16 = US16::US16_TypeKind;
            US17::US17_Some(v23)
        } else {
            US17::US17_None
        }
    }
}
fn classify_363(mut nominals: Rc<UH0>, mut s: Rc<str>) -> US16 {
    let mut separator: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let lines_v3: Rc<UH0> = split_list_36(separator, s);
    let lines_v4: Rc<UH0> = undocumented_232(lines_v3);
    let mut code: Rc<str> = joined_lines_174(lines_v4.clone());
    let mut v6: US17 = test_or_type_366(code);
    match v6 {
        US17::US17_None => {
            header_kind_364(nominals, &lines_v4)
        }
        US17::US17_Some(k) => {
            let mut k: US16 = k;
            k
        }
    }
}
fn row_for_362(mut tlds: US4, mut nominals: Rc<UH0>, mut v2: i32, mut block: Rc<str>, mut k: i32) -> (US16, bool, i32) {
    let mut v5: i32 = ruled_weight_80(tlds, nominals.clone(), block.clone());
    let mut v6: i32 = cell_limit_244(k);
    let mut v7: i32 = weight_value_86(v6);
    let mut gap: i32 = v5.wrapping_sub(v7);
    let mut v9: US16 = classify_363(nominals, block);
    let v10: bool = gap > 0i32;
    let mut v11: i32 = if v10 {
        gap
    } else {
        0i32
    };
    (v9, v10, v11)
}
fn kinds_from_360(mut tlds: US4, mut nominals: Rc<UH0>, mut v2: Rc<UH5>, mut k_v3: i32, mut v4: Rc<UH12>) -> Rc<UH12> {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH5::UH5_Cons(b_v7, b_v8, bs) => {
                let b_v7: i32 = b_v7;
                let b_v8: Rc<str> = b_v8;
                let mut bs: Rc<UH5> = bs;
                let k_v10: i32 = k_v3.wrapping_add(1i32);
                let (mut v11, mut v12, mut v13): (US16, bool, i32) = row_for_362(tlds.clone(), nominals.clone(), b_v7, b_v8, k_v3);
                let mut acc: Rc<UH12> = Rc::new(UH12::UH12_Cons(v11, v12, v13, v4));
                (v2, k_v3, v4) = (bs, k_v10, acc);
                continue;
            }
            UH5::UH5_Nil => {
                let mut s: Rc<UH12> = { thread_local!{ static CASE: Rc<UH12> = Rc::new(UH12::UH12_Nil); } CASE.with(|case| case.clone()) };
                return method361(v4, s);
            }
        }
    }
}
fn kinds_359(mut tlds: US4, mut nominals: Rc<UH0>, mut source: Rc<str>) -> Rc<UH12> {
    let mut bs: Rc<UH5> = blocks_251(source);
    let mut k: i32 = 1i32;
    let mut acc: Rc<UH12> = { thread_local!{ static CASE: Rc<UH12> = Rc::new(UH12::UH12_Nil); } CASE.with(|case| case.clone()) };
    kinds_from_360(tlds, nominals, bs, k, acc)
}
fn kind_name_368(mut v0: US16) -> Rc<str> {
    match v0 {
        US16::US16_CodeKind => {
            let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("code"); } LIT.with(|lit| lit.clone()) };
            v1
        }
        US16::US16_DataKind => {
            let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("data"); } LIT.with(|lit| lit.clone()) };
            v2
        }
        US16::US16_TemplateKind => {
            let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("template"); } LIT.with(|lit| lit.clone()) };
            v3
        }
        US16::US16_TestKind => {
            let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("test"); } LIT.with(|lit| lit.clone()) };
            v5
        }
        US16::US16_TypeKind => {
            let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("type"); } LIT.with(|lit| lit.clone()) };
            v4
        }
    }
}
fn method367(mut v0: Rc<UH12>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH12::UH12_Cons(k, v3, x, v5) => {
            let mut k: US16 = k;
            let mut v3: bool = v3;
            let mut x: i32 = x;
            let mut v5: Rc<UH12> = v5;
            let mut v6: Rc<UH0> = method367(v5, s);
            let a_v7: Rc<str> = kind_name_368(k);
            let b_v10: Rc<str> = if v3 {
                let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t1\t"); } LIT.with(|lit| lit.clone()) };
                v8
            } else {
                let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t0\t"); } LIT.with(|lit| lit.clone()) };
                v9
            };
            let b_v12: Rc<str> = format_real_247(x);
            let mut v13: Rc<str> = string_concat(&[&*a_v7, &*b_v10, &*b_v12]);
            Rc::new(UH0::UH0_Cons(v13, v6))
        }
        UH12::UH12_Nil => {
            s
        }
    }
}
fn kind_rows_358(mut tlds: US4, mut text: Rc<str>, mut source: Rc<str>) -> Rc<str> {
    let mut nominals: Rc<UH0> = wire_list_73(text);
    let mut v4: Rc<UH12> = kinds_359(tlds, nominals, source);
    let s_v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let backend_v6: Rc<UH0> = method367(v4, s_v5);
    let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v8: i32 = 0i32;
    let mut v9: i32 = method26(acc.clone(), backend_v6, s_v8);
    let backend_v10: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
    let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v10).as_ref().clone());
    let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v13: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v12));
    v13
}
fn kind_rows_357(mut backend_v0: Rc<str>) -> Rc<str> {
    let mut v2: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v0);
    let mut v4: Vec<u8> = v2.unwrap();
    let mut bytes: Vec<u8> = method44(v4);
    let mut v7: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes);
    let mut backend_v9: std::string::String = v7.unwrap();
    let mut source: Rc<str> = Rc::<str>::from(String::as_str(&backend_v9));
    let mut tlds: US4 = US4::US4_Iana;
    let mut nominals: Rc<str> = nominals_of_45(backend_v0, source.clone());
    kind_rows_358(tlds, nominals, source)
}
fn method356(mut v0: Rc<UH0>, mut s: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(path, v3) => {
            let mut path: Rc<str> = path;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method356(v3, s);
            let mut v5: Rc<str> = kind_rows_357(path);
            Rc::new(UH0::UH0_Cons(v5, v4))
        }
        UH0::UH0_Nil => {
            s
        }
    }
}
fn kinds_line_336(mut v0: Rc<UH0>) -> Rc<str> {
    let s_v1: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let backend_v2: Rc<UH0> = method356(v0, s_v1);
    let mut acc: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v4: i32 = 0i32;
    let mut v5: i32 = method26(acc.clone(), backend_v2, s_v4);
    let backend_v6: Rc<Vec<Rc<str>>> = Rc::new(acc.borrow().clone());
    let mut items: Rc<RefCell<Vec<Rc<str>>>> = SpiralArray::sa_from_vec((backend_v6).as_ref().clone());
    let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut rows: Rc<str> = Rc::<str>::from((*items.borrow()).join(&*v8));
    kinds_line_of_rows_337(rows)
}
fn refused_369(mut x: i32) -> i32 {
    let mut b: Rc<str> = format_real_247(x);
    let mut backend: Rc<str> = string_concat(&["cell-budget: ", &*b, " definition(s) over the cell budget; split them"]);
    eprintln!("{}", backend);
    1i32
}
fn spiral_main() -> i32 {
    let mut index: i32 = 0i32;
    let mut args: Rc<UH0> = arguments_from_0(index);
    warned_stale_3();
    let i_v2: i32 = 0i32;
    let mut v3: Rc<dyn Fn(Rc<UH0>) -> US3> = method27(i_v2);
    let body_v4: US3 = v3(args.clone());
    let mut v5: bool = match body_v4 {
        US3::US3_None => {
            true
        }
        _ => {
            false
        }
    };
    let mut v6: bool = v5 != true;
    if v6 {
        printed_stamps_28()
    } else {
        let i_v8: i32 = 0i32;
        let mut v9: Rc<dyn Fn(Rc<UH0>) -> US3> = method29(i_v8);
        let body_v10: US3 = v9(args.clone());
        let mut v11: bool = match body_v10 {
            US3::US3_None => {
                true
            }
            _ => {
                false
            }
        };
        let mut check: bool = v11 != true;
        let i_v13: i32 = 0i32;
        let mut v14: Rc<dyn Fn(Rc<UH0>) -> US3> = method30(i_v13);
        let body_v15: US3 = v14(args.clone());
        let v16: bool = match body_v15 {
            US3::US3_None => {
                true
            }
            _ => {
                false
            }
        };
        let mut granular: bool = v16 != true;
        let s_v18: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v19: Rc<UH0> = method31(args, s_v18);
        let s_v20: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let files_v21: Rc<UH0> = method32(v19, s_v20);
        let s_v22: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
        let mut rows: Rc<UH2> = method39(granular, files_v21.clone(), s_v22);
        method325(rows.clone());
        let s_v24: i32 = 0i32;
        let files_v25: i32 = method326(files_v21.clone(), s_v24);
        let backend_v26: Rc<str> = report_line_327(rows.clone(), files_v25);
        println!("{}", backend_v26);
        if granular {
            let backend_v27: Rc<str> = kinds_line_336(files_v21);
            println!("{}", backend_v27);
            ()
        };
        let mut kind: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("over_budget"); } LIT.with(|lit| lit.clone()) };
        let mut over: i32 = count_of_331(kind, rows);
        let v31: bool = if check {
            let v30: bool = over > 0i32;
            v30
        } else {
            false
        };
        if v31 {
            refused_369(over)
        } else {
            0i32
        }
    }
}
fn main() { #[cfg(target_arch = "wasm32")] { spiral_main(); return; }
    let main = std::thread::Builder::new().stack_size(1 << 30).spawn(spiral_main).unwrap();
    std::process::exit(match main.join() { Ok(code) => code, Err(_) => 1 });
}
pub type SpiralShape_652accfc6a8d = Mut0;
pub type SpiralShape_97df63ebabc3 = Mut1;
