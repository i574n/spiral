#![allow(unused_mut, unused_variables, unused_imports, unused_parens, unused_braces, unused_assignments, dead_code, non_snake_case, non_camel_case_types, unreachable_code, while_true)] #![recursion_limit = "256"]
use std::cell::RefCell;
use std::rc::Rc;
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
    let mut backend_v0: usize = std::env::args().count();
    let x_v1: i32 = ((backend_v0) as i32);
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
        US0::US0_Some(argument_v10) => {
            let argument_v10: Rc<str> = argument_v10;
            let index_v11: i32 = index_v0.wrapping_add(1i32);
            let mut v12: Rc<UH0> = arguments_from_0(index_v11);
            Rc::new(UH0::UH0_Cons(argument_v10, v12))
        }
    }
}
fn stale_line_5(mut b_v0: Rc<str>) -> Rc<str> {
    let mut v2: Rc<str> = string_concat(&["cell-budget: stale for ", &*b_v0, "; regenerate (SpiralCompiler --backend Rust cell_budget_cli.spi cell_budget_cli.rs in apps/cells/budget, then cargo build --release)"]);
    v2
}
fn method4(mut v0: Rc<UH1>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH1::UH1_Cons(path_v1, _, v3) => {
                let path_v1: Rc<str> = path_v1;
                let mut v3: Rc<UH1> = v3;
                let backend_v4: Rc<str> = stale_line_5(path_v1);
                eprintln!("{}", backend_v4);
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
    let mut path_buf_v6: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let mut v8: bool = path_buf_v6.exists();
    if v8 {
        let v10: bool = path_buf_v6.is_file();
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
    let result_v22: Rc<str> = Rc::<str>::from(String::as_str(&backend_v20));
    let v24: bool = true; result_v22 });
    let backend_v26: Option<Rc<str>> = _optionm_map_;
    let x_v27: Option<Rc<str>> = method14(backend_v26);
    let mut v28: Rc<dyn Fn((Rc<str>)) -> US0> = closure0();
    let mut backend_v29: Option<US0> = x_v27.map(|x| v28(x));
    let v31: US0 = US0::US0_None;
    let value_v32: US0 = v31.clone();
    let v33: US0 = backend_v29.unwrap_or(value_v32);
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
    let result_v19: Rc<str> = Rc::<str>::from(String::as_str(&backend_v17));
    let v21: bool = true; result_v19 });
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
    let mut path_buf_v14: std::path::PathBuf = method16(x_v13);
    let x_v16: std::path::Display = path_buf_v14.display();
    let backend_v18: std::string::String = format!("{}", x_v16);
    let mut v20: Rc<str> = Rc::<str>::from(String::as_str(&backend_v18));
    v20
}
fn run_12(mut v0: Rc<str>, mut v1: Rc<dyn Fn(u8) -> Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>>>, mut v2: u8, mut x_v3: Rc<str>, mut path_v4: Rc<str>) -> Result<std::path::PathBuf, std::io::Error> {
    let name_v5: Rc<str> = get_file_name_13(path_v4.clone());
    let backend_v6: Option<Rc<str>> = directory_get_parent_15(path_v4.clone());
    let x_v7: Option<Rc<str>> = method14(backend_v6);
    let mut v8: Rc<dyn Fn((Rc<str>)) -> US0> = closure0();
    let mut backend_v9: Option<US0> = x_v7.map(|x| v8(x));
    let mut v11: US0 = US0::US0_None;
    let value_v12: US0 = v11.clone();
    let parent_v13: US0 = backend_v9.unwrap_or(value_v12);
    let mut v14: bool = v2 >= 11u8;
    if v14 {
        let a_v15: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / "); } LIT.with(|lit| lit.clone()) };
        let b_v16: Rc<str> = Rc::<str>::from(format!("path: {} / n: {} / path': {} / name: {}", v0, v2, path_v4, name_v5));
        let x_v17: Rc<str> = string_concat(&[&*a_v15, &*b_v16]);
        let v19: std::io::Error = std::io::Error::new(std::io::ErrorKind::Other, &*x_v17);
        let v21: Result<std::path::PathBuf, std::io::Error> = Err(v19);
        v21
    } else {
        match parent_v13 {
            US0::US0_Some(parent_v22) => {
                let parent_v22: Rc<str> = parent_v22;
                let v23: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                let v24: bool = path_v4 != v23 ;
                if v24 {
                    let v25: u8 = v2.wrapping_add(1u8);
                    let mut v26: Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>> = v1(v25);
                    let mut v27: Result<std::path::PathBuf, std::io::Error> = v26(parent_v22);
                    let mut fn_v28: Rc<dyn Fn(std::io::Error) -> Rc<str>> = method17();
                    let backend_v30: Result<std::path::PathBuf, Rc<str>> = v27.map_err(|x| fn_v28(x));
                    let mut ok_v31: Rc<dyn Fn(std::path::PathBuf) -> US1> = method18();
                    let mut error_v32: Rc<dyn Fn(Rc<str>) -> US1> = method19();
                    let v33: US1 = match backend_v30 { Ok(x) => ok_v31(x), Err(e) => error_v32(e) };
                    match v33 {
                        US1::US1_Error(error__v48) => {
                            let error__v48: Rc<str> = error__v48;
                            let a_v49: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / "); } LIT.with(|lit| lit.clone()) };
                            let b_v50: Rc<str> = Rc::<str>::from(format!("error': {} / error: {} / name: {}", error__v48, x_v3, name_v5));
                            let x_v51: Rc<str> = string_concat(&[&*a_v49, &*b_v50]);
                            let v53: std::io::Error = std::io::Error::new(std::io::ErrorKind::Other, &*x_v51);
                            let v55: Result<std::path::PathBuf, std::io::Error> = Err(v53);
                            v55
                        }
                        US1::US1_Ok(parent__v34) => {
                            let parent__v34: std::path::PathBuf = parent__v34;
                            let mut path_buf_v35: std::path::PathBuf = method16(parent__v34);
                            let backend_v37: std::path::Display = path_buf_v35.display();
                            let x_v38: Rc<str> = Rc::<str>::from(format!("{}", backend_v37));
                            let x_v39: Rc<str> = method20(x_v38, name_v5);
                            let x_v41: &str = &*x_v39;
                            let backend_v43: std::string::String = String::from(x_v41);
                            let v45: std::path::PathBuf = std::path::PathBuf::from(backend_v43);
                            let v47: Result<std::path::PathBuf, std::io::Error> = Ok(v45);
                            v47
                        }
                    }
                } else {
                    let a_v58: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / run / The file or directory is not a reparse point. / "); } LIT.with(|lit| lit.clone()) };
                    let b_v59: Rc<str> = Rc::<str>::from(format!("path: {} / error: {} / path': {} / name: {}", v0, x_v3, path_v4, name_v5));
                    let x_v60: Rc<str> = string_concat(&[&*a_v58, &*b_v59]);
                    let v62: std::io::Error = std::io::Error::new(std::io::ErrorKind::Other, &*x_v60);
                    let v64: Result<std::path::PathBuf, std::io::Error> = Err(v62);
                    v64
                }
            }
            _ => {
                let a_v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("file_system.read_link / run / The file or directory is not a reparse point. / "); } LIT.with(|lit| lit.clone()) };
                let b_v67: Rc<str> = Rc::<str>::from(format!("path: {} / error: {} / path': {} / name: {}", v0, x_v3, path_v4, name_v5));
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
    let mut ok_v8: Rc<dyn Fn(std::path::PathBuf) -> US1> = method18();
    let mut error_v9: Rc<dyn Fn(Rc<str>) -> US1> = method19();
    let result_v10: US1 = match backend_v7 { Ok(x) => ok_v8(x), Err(e) => error_v9(e) };
    match result_v10 {
        US1::US1_Error(error_v14) => {
            let error_v14: Rc<str> = error_v14;
            let ___v15: Rc<dyn Fn(u8) -> Rc<dyn Fn(Rc<str>) -> Result<std::path::PathBuf, std::io::Error>>> = closure4(backend_v0.clone());
            run_12(backend_v0, ___v15, backend_v1, error_v14, backend_v2)
        }
        US1::US1_Ok(x_v11) => {
            let x_v11: std::path::PathBuf = x_v11;
            let mut v13: Result<std::path::PathBuf, std::io::Error> = Ok(x_v11);
            v13
        }
    }
}
fn directory_exists_21(mut backend_v0: Rc<str>) -> bool {
    let x_v2: &str = &*backend_v0;
    let backend_v4: std::string::String = String::from(x_v2);
    let mut path_v6: std::path::PathBuf = std::path::PathBuf::from(backend_v4);
    let mut v8: bool = path_v6.exists();
    if v8 {
        let v10: bool = path_v6.is_dir();
        v10
    } else {
        false
    }
}
fn read_link_10(mut run_v0: Rc<str>) -> Result<std::path::PathBuf, std::io::Error> {
    let mut v1: bool = directory_exists_21(run_v0.clone());
    if v1 {
        let mut v3: Result<std::path::PathBuf, std::io::Error> = std::fs::read_link(&*run_v0);
        v3
    } else {
        let n_v4: u8 = 0u8;
        method11(run_v0.clone(), n_v4, run_v0)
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
fn normalize_path_9(mut path_v0: Rc<str>) -> Rc<str> {
    let mut v1: bool = &*path_v0 == "";
    if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v2
    } else {
        let mut v3: Result<std::path::PathBuf, std::io::Error> = read_link_10(path_v0.clone());
        let backend_v5: Option<std::path::PathBuf> = v3.ok();
        let x_v6: Option<std::path::PathBuf> = method22(backend_v5);
        let mut v7: Rc<dyn Fn((std::path::PathBuf)) -> US2> = closure6();
        let mut backend_v8: Option<US2> = x_v6.map(|x| v7(x));
        let v10: US2 = US2::US2_None;
        let value_v11: US2 = v10.clone();
        let mut v12: US2 = backend_v8.unwrap_or(value_v11);
        let result_v19: Rc<str> = match v12 {
            US2::US2_None => {
                path_v0.clone()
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
            path_v0.clone()
        } else {
            result_v19
        };
        let search_v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\\\?\\"); } LIT.with(|lit| lit.clone()) };
        let v23: bool = result_v21.starts_with(&*search_v22);
        let result__v30: Rc<str> = if v23 {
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
        let v31: i32 = (result__v30.clone().len() as i32);
        let v32: bool = v31 < 2i32;
        if v32 {
            path_v0
        } else {
            let backend_v33: Rc<str> = string_slice(&result__v30.clone(), 0i32 as i64, 0i32 as i64);
            let a_v34: Rc<str> = Rc::<str>::from(backend_v33.to_lowercase());
            let backend_v35: i32 = v31.wrapping_sub(1i32);
            let b_v36: Rc<str> = string_slice(&result__v30, 1i32 as i64, backend_v35 as i64);
            let backend_v37: Rc<str> = string_concat(&[&*a_v34, &*b_v36]);
            let old_v38: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\"); } LIT.with(|lit| lit.clone()) };
            let new_v39: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("/"); } LIT.with(|lit| lit.clone()) };
            let v40: Rc<str> = Rc::<str>::from(backend_v37.replace(&*old_v38, &*new_v39));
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
fn method24(mut v0: Rc<Vec<Rc<str>>>, mut backend_v1: i32, mut v2: Rc<UH0>) -> Rc<UH0> {
    loop {
        let mut v3: bool = backend_v1 < 0i32;
        if v3 {
            return v2;
        } else {
            let x_v4: usize = ((backend_v1) as usize);
            let item_v5: Rc<str> = (v0)[x_v4].clone();
            let i_v6: i32 = backend_v1.wrapping_sub(1i32);
            let acc_v7: Rc<UH0> = Rc::new(UH0::UH0_Cons(item_v5, v2));
            (backend_v1, v2) = (i_v6, acc_v7);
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
                let s_v5: i32 = v2.wrapping_add(1i32);
                (v1, v2) = (v4, s_v5);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn stale_7(mut a_v0: Rc<str>, mut b_v1: Rc<str>, mut v2: Rc<str>) -> bool {
    let path_v4: Rc<str> = string_concat(&[&*a_v0, "/", &*b_v1]);
    let mut v5: bool = file_exists_8(path_v4.clone());
    if v5 {
        let mut path_v6: Rc<str> = normalize_path_9(path_v4);
        let mut v8: Result<std::fs::File, std::io::Error> = std::fs::File::open(&*path_v6);
        let file_v10: std::fs::File = v8.unwrap();
        let reader_v12: std::io::BufReader<std::fs::File> = std::io::BufReader::new(file_v10);
        let mut reader_v14: std::io::BufReader<std::io::BufReader<std::fs::File>> = std::io::BufReader::new(reader_v12);
        let v16: bool = true; let mut reader_v14 = reader_v14;
        let v18: bool = true; let result : sha2::Sha256 = sha2::Digest::new();
        let mut hasher_v20: sha2::Sha256 = result;
        let v22: bool = true; let mut hasher_v20 = hasher_v20;
        let x_v23: usize = ((0i32) as usize);
        let mut buffer_v25: _ = [0u8; 1024i32 as usize];
        let mut v27: bool = true; loop { // rust.loop 1;
        let v29: bool = true; let mut buffer_v25 = buffer_v25;
        let count_v31: Result<usize, std::io::Error> = std::io::Read::read(&mut reader_v14, &mut buffer_v25);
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
        let backend_v41: usize = buffer_v25.len();
        let v42: bool = backend_v39 == backend_v41 ;
        let v47: &_ = if v42 {
            let v44: &_ = &buffer_v25[x_v23..];
            v44
        } else {
            let v46: &_ = &buffer_v25[x_v23..x_v38];
            v46
        };
        let v49: bool = true; sha2::Digest::update(&mut hasher_v20, v47);
        let v51: bool = true; } // rust.loop 3;
        let v53: &[u8] = &sha2::Digest::finalize(hasher_v20);
        let v55: Vec<u8> = v53.iter().map(|x| *x).collect::<Vec<_>>();
        let mut v57: Rc<dyn Fn((u8)) -> Rc<str>> = closure7();
        let backend_v58: Vec<Rc<str>> = v55.iter().map(|x| v57(x.clone())).collect::<Vec<_>>();
        let vec_v59: Vec<Rc<str>> = method23(backend_v58);
        let backend_v60: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(vec_v59));
        let backend_v61: Rc<Vec<Rc<str>>> = Rc::new((backend_v60).borrow().clone());
        let backend_v62: usize = (backend_v61).len();
        let x_v63: i32 = ((backend_v62) as i32);
        let i_v64: i32 = x_v63.wrapping_sub(1i32);
        let acc_v65: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let backend_v66: Rc<UH0> = method24(backend_v61, i_v64, acc_v65);
        let backend_v67: Rc<str> = method25();
        let acc_v68: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
        let s_v69: i32 = 0i32;
        let v70: i32 = method26(acc_v68.clone(), backend_v66, s_v69);
        let backend_v71: Rc<Vec<Rc<str>>> = Rc::new(acc_v68.borrow().clone());
        let items_v72: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v71).as_ref().clone()));
        let x_v73: Rc<str> = Rc::<str>::from((*items_v72.borrow()).join(&*backend_v67));
        let v74: Result<Rc<str>, std::io::Error> = Ok::<Rc<str>, std::io::Error>(x_v73);
        let v76: Rc<str> = v74.unwrap();
        let v77: bool = &*v76 != &*v2;
        v77
    } else {
        false
    }
}
fn warned_stale_3() -> () {
    let root_v0: Rc<str> = spiral_root_6();
    let mut v1: bool = &*root_v0 != "";
    let mut v5: bool = if v1 {
        let s_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/budget/cell_budget_cli.spi"); } LIT.with(|lit| lit.clone()) };
        let s_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("f7a64886fc2d9f568c19a571d1dc2b8c5a6b9a202fe9c0b777cf79a0bd81dd4f"); } LIT.with(|lit| lit.clone()) };
        stale_7(root_v0.clone(), s_v2, s_v3)
    } else {
        false
    };
    let mut v11: Rc<UH1> = if v5 {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/budget/cell_budget_cli.spi"); } LIT.with(|lit| lit.clone()) };
        let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("f7a64886fc2d9f568c19a571d1dc2b8c5a6b9a202fe9c0b777cf79a0bd81dd4f"); } LIT.with(|lit| lit.clone()) };
        let mut v8: Rc<UH1> = { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) };
        Rc::new(UH1::UH1_Cons(v6, v7, v8))
    } else {
        { thread_local!{ static CASE: Rc<UH1> = Rc::new(UH1::UH1_Nil); } CASE.with(|case| case.clone()) }
    };
    let mut v15: bool = if v1 {
        let s_v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget_ruled.spi"); } LIT.with(|lit| lit.clone()) };
        let s_v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("b53c7f8ad92a8ab1106f89af224bb98ae120b3c6f037e9e47b7a8e163ebf2f76"); } LIT.with(|lit| lit.clone()) };
        stale_7(root_v0.clone(), s_v12, s_v13)
    } else {
        false
    };
    let v19: Rc<UH1> = if v15 {
        let v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget_ruled.spi"); } LIT.with(|lit| lit.clone()) };
        let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("b53c7f8ad92a8ab1106f89af224bb98ae120b3c6f037e9e47b7a8e163ebf2f76"); } LIT.with(|lit| lit.clone()) };
        Rc::new(UH1::UH1_Cons(v16, v17, v11))
    } else {
        v11
    };
    let v23: bool = if v1 {
        let s_v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget.spi"); } LIT.with(|lit| lit.clone()) };
        let s_v21: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("440a7eb5793093c10ad88100a052c43ec988dc3ac5a6db0e2ab93d2fa9ba1106"); } LIT.with(|lit| lit.clone()) };
        stale_7(root_v0, s_v20, s_v21)
    } else {
        false
    };
    let mut v27: Rc<UH1> = if v23 {
        let v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("apps/cells/spi/cell_budget.spi"); } LIT.with(|lit| lit.clone()) };
        let v25: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("440a7eb5793093c10ad88100a052c43ec988dc3ac5a6db0e2ab93d2fa9ba1106"); } LIT.with(|lit| lit.clone()) };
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
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("440a7eb5793093c10ad88100a052c43ec988dc3ac5a6db0e2ab93d2fa9ba1106  apps/cells/spi/cell_budget.spi"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v0);
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("b53c7f8ad92a8ab1106f89af224bb98ae120b3c6f037e9e47b7a8e163ebf2f76  apps/cells/spi/cell_budget_ruled.spi"); } LIT.with(|lit| lit.clone()) };
    println!("{}", v1);
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("f7a64886fc2d9f568c19a571d1dc2b8c5a6b9a202fe9c0b777cf79a0bd81dd4f  apps/cells/budget/cell_budget_cli.spi"); } LIT.with(|lit| lit.clone()) };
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
fn method31(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method31(v3, s_v1);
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
            s_v1
        }
    }
}
fn method33(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method33(v3, s_v1);
            Rc::new(UH0::UH0_Cons(v2, v4))
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn method35(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method35(v3, s_v1);
            let mut v5: bool = &*v2 != "";
            if v5 {
                Rc::new(UH0::UH0_Cons(v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn method37(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(v2, v3) => {
                let mut v2: Rc<str> = v2;
                let mut v3: Rc<UH0> = v3;
                let s_v4: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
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
    let separator_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<UH0> = split_list_36(separator_v2, s_v1);
    let s_v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method35(v3, s_v4)
}
fn method32(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(path_v2, v3) => {
            let path_v2: Rc<str> = path_v2;
            let mut v3: Rc<UH0> = v3;
            let s_v4: Rc<UH0> = method32(v3, s_v1);
            let mut v5: Rc<UH0> = files_of_34(path_v2);
            method33(v5, s_v4)
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn method40(mut v0: Rc<UH2>, mut s_v1: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v0) {
        UH2::UH2_Cons(v2, v3, v4) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<str> = v3;
            let mut v4: Rc<UH2> = v4;
            let mut v5: Rc<UH2> = method40(v4, s_v1);
            Rc::new(UH2::UH2_Cons(v2, v3, v5))
        }
        UH2::UH2_Nil => {
            s_v1
        }
    }
}
fn row_of_43(mut s_v0: Rc<str>) -> (Rc<str>, Rc<str>) {
    let separator_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator_v1.clone(), s_v0.clone());
    match Rc::unwrap_or_clone(v2) {
        UH0::UH0_Cons(v3, backend_v4) => {
            let mut v3: Rc<str> = v3;
            let backend_v4: Rc<UH0> = backend_v4;
            let acc_v5: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
            let s_v6: i32 = 0i32;
            let mut v7: i32 = method26(acc_v5.clone(), backend_v4, s_v6);
            let mut backend_v8: Rc<Vec<Rc<str>>> = Rc::new(acc_v5.borrow().clone());
            let items_v9: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v8).as_ref().clone()));
            let v10: Rc<str> = Rc::<str>::from((*items_v9.borrow()).join(&*separator_v1));
            (v3, v10)
        }
        UH0::UH0_Nil => {
            let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            (v11, s_v0)
        }
    }
}
fn method42(mut v0: Rc<UH0>, mut s_v1: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(row_v2, v3) => {
            let row_v2: Rc<str> = row_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH2> = method42(v3, s_v1);
            let (mut v5, mut v6): (Rc<str>, Rc<str>) = row_of_43(row_v2);
            Rc::new(UH2::UH2_Cons(v5, v6, v4))
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn method44(mut v0: Vec<u8>) -> Vec<u8> {
    v0
}
fn method48(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method48(v3, s_v1);
            let mut v5: bool = &*v2 != "";
            if v5 {
                Rc::new(UH0::UH0_Cons(v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn lines_of_47(mut s_v0: Rc<str>) -> Rc<UH0> {
    let separator_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator_v1, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method48(v2, s_v3)
}
fn tail_after_53(mut backend_v0: i32, mut backend_v1: Rc<str>) -> Rc<str> {
    let n_v2: i32 = (backend_v1.clone().len() as i32);
    let mut v3: bool = backend_v0 >= n_v2;
    if v3 {
        let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v4
    } else {
        let backend_v5: i32 = n_v2.wrapping_sub(backend_v0);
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
                let i_v8: i32 = v2.wrapping_add(1i32);
                v2 = i_v8;
                continue;
            } else {
                return v2;
            }
        }
    }
}
fn method56(mut v0: Rc<Vec<char>>, mut v1: i32, mut backend_v2: i32, mut v3: Rc<UH3>) -> Rc<UH3> {
    loop {
        let mut v4: bool = backend_v2 >= v1;
        if v4 {
            return v3;
        } else {
            let x_v5: usize = ((backend_v2) as usize);
            let item_v6: char = (v0)[x_v5].clone();
            let i_v7: i32 = backend_v2.wrapping_add(1i32);
            let mut v8: u32 = u32::from(item_v6);
            let mut v9: i32 = (v8 as i32);
            let acc_v10: Rc<UH3> = Rc::new(UH3::UH3_Cons(v9, v3));
            (backend_v2, v3) = (i_v7, acc_v10);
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
                let s_v4: Rc<UH3> = Rc::new(UH3::UH3_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn run_while_58(mut f_v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>, mut v2: Rc<UH3>) -> (Rc<UH3>, Rc<UH3>) {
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
                    UH3::UH3_Cons(v6, cps_v7) => {
                        let mut v6: i32 = *v6;
                        let cps_v7: Rc<UH3> = cps_v7.clone();
                        let mut v8: bool = f_v0(v6);
                        if v8 {
                            let acc_v9: Rc<UH3> = Rc::new(UH3::UH3_Cons(v6, v2));
                            (v1, v2) = (cps_v7, acc_v9);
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
fn ascii_alnum_61(mut c_v0: i32) -> bool {
    let mut v1: bool = ascii_letter_62(c_v0);
    if v1 {
        true
    } else {
        let mut v2: bool = c_v0 >= 48i32;
        if v2 {
            let mut v3: bool = c_v0 <= 57i32;
            v3
        } else {
            false
        }
    }
}
fn word_char_60(mut c_v0: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c_v0);
    if v1 {
        true
    } else {
        let mut v2: bool = c_v0 == 95i32;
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
fn ident_run_57(mut cps_v0: Rc<UH3>) -> (Rc<UH3>, Rc<UH3>) {
    let f_v1: Rc<dyn Fn(i32) -> bool> = closure11();
    let acc_v2: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut v3, mut v4): (Rc<UH3>, Rc<UH3>) = run_while_58(f_v1, cps_v0, acc_v2);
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
    let x_v9: i32 = ((backend_v8) as i32);
    let i_v10: i32 = 0i32;
    let acc_v11: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let cps_v12: Rc<UH3> = method56(backend_v7, x_v9, i_v10, acc_v11);
    let (mut v13, mut v14): (Rc<UH3>, Rc<UH3>) = ident_run_57(cps_v12);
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
                let s_v18: Rc<str> = string_concat(&[&*a_v1, &*b_v17]);
                (v0, a_v1) = (v3, s_v18);
                continue;
            }
            UH3::UH3_Nil => {
                return a_v1;
            }
        }
    }
}
fn written_of_65(mut v0: Rc<UH3>) -> Rc<str> {
    let s_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method66(v0, s_v1)
}
fn nominal_of_52(mut s_v0: Rc<str>) -> US0 {
    let at_v1: i32 = 2i32;
    let rest_v2: Rc<str> = tail_after_53(at_v1, s_v0.clone());
    let name_v3: Rc<UH3> = nominal_name_54(rest_v2.clone());
    let first_v4: i32 = first_point_63(&name_v3);
    let mut v5: bool = nominal_line_64(s_v0, rest_v2, first_v4);
    if v5 {
        let mut v6: Rc<str> = written_of_65(name_v3);
        US0::US0_Some(v6)
    } else {
        US0::US0_None
    }
}
fn method51(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(line_v2, v3) => {
                let line_v2: Rc<str> = line_v2;
                let mut v3: Rc<UH0> = v3;
                let mut v4: US0 = nominal_of_52(line_v2);
                let s_v8: Rc<UH0> = match v4 {
                    US0::US0_None => {
                        v1
                    }
                    US0::US0_Some(n_v5) => {
                        let n_v5: Rc<str> = n_v5;
                        Rc::new(UH0::UH0_Cons(n_v5, v1))
                    }
                };
                (v0, v1) = (v3, s_v8);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn declared_nominals_50(mut backend_v0: Rc<str>) -> Rc<UH0> {
    let separator_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let old_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\r\n"); } LIT.with(|lit| lit.clone()) };
    let s_v3: Rc<str> = Rc::<str>::from(backend_v0.replace(&*old_v2, &*separator_v1));
    let mut v4: Rc<UH0> = split_list_36(separator_v1, s_v3);
    let s_v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v6: Rc<UH0> = method51(v4, s_v5);
    let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method37(v6, s_v7)
}
fn nominals_wire_49(mut source_v0: Rc<str>) -> Rc<str> {
    let backend_v1: Rc<UH0> = declared_nominals_50(source_v0);
    let acc_v2: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v3: i32 = 0i32;
    let mut v4: i32 = method26(acc_v2.clone(), backend_v1, s_v3);
    let backend_v5: Rc<Vec<Rc<str>>> = Rc::new(acc_v2.borrow().clone());
    let items_v6: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v5).as_ref().clone()));
    let mut v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v8: Rc<str> = Rc::<str>::from((*items_v6.borrow()).join(&*v7));
    v8
}
fn declared_46(mut source_v0: Rc<str>) -> Rc<UH0> {
    let text_v1: Rc<str> = nominals_wire_49(source_v0);
    lines_of_47(text_v1)
}
fn method68(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2;
            let mut v3: Rc<UH0> = v3;
            let s_v4: Rc<UH0> = method68(v3, s_v1);
            let mut v6: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v2);
            let mut v8: Vec<u8> = v6.unwrap();
            let bytes_v9: Vec<u8> = method44(v8);
            let mut v11: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes_v9);
            let backend_v13: std::string::String = v11.unwrap();
            let source_v15: Rc<str> = Rc::<str>::from(String::as_str(&backend_v13));
            let v16: Rc<UH0> = declared_46(source_v15);
            method33(v16, s_v4)
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn imported_67(mut v0: Rc<str>, mut v1: Rc<str>) -> Rc<UH0> {
    let text_v2: Rc<str> = cells_budget_imports(&*v0, &*v1);
    let mut v3: Rc<UH0> = lines_of_47(text_v2);
    let s_v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method68(v3, s_v4)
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
                let i_v4: i32 = 0i32;
                let mut v5: Rc<dyn Fn(Rc<UH0>) -> US3> = method71(v2.clone(), i_v4);
                let body_v6: US3 = v5(v1.clone());
                let mut v7: bool = match body_v6 {
                    US3::US3_None => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let mut v8: bool = v7 != true;
                let s_v10: Rc<UH0> = if v8 {
                    v1
                } else {
                    Rc::new(UH0::UH0_Cons(v2, v1))
                };
                (v0, v1) = (v3, s_v10);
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
fn nominals_of_45(mut path_v0: Rc<str>, mut source_v1: Rc<str>) -> Rc<str> {
    let mut v2: Rc<UH0> = declared_46(source_v1.clone());
    let s_v3: Rc<UH0> = imported_67(path_v0, source_v1);
    let names_v4: Rc<UH0> = method33(v2, s_v3);
    let backend_v5: Rc<UH0> = distinct_69(names_v4);
    let acc_v6: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v7: i32 = 0i32;
    let mut v8: i32 = method26(acc_v6.clone(), backend_v5, s_v7);
    let mut backend_v9: Rc<Vec<Rc<str>>> = Rc::new(acc_v6.borrow().clone());
    let items_v10: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v9).as_ref().clone()));
    let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v12: Rc<str> = Rc::<str>::from((*items_v10.borrow()).join(&*v11));
    v12
}
fn wire_list_74(mut s_v0: Rc<str>) -> Rc<UH0> {
    let mut v1: bool = &*s_v0 == "";
    if v1 {
        { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) }
    } else {
        let separator_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
        split_list_36(separator_v3, s_v0)
    }
}
fn method76(mut v0: Rc<UH4>, mut s_v1: Rc<UH4>) -> Rc<UH4> {
    match Rc::unwrap_or_clone(v0) {
        UH4::UH4_Cons(v2, v3) => {
            let mut v2: US5 = v2;
            let mut v3: Rc<UH4> = v3;
            let mut v4: Rc<UH4> = method76(v3, s_v1);
            Rc::new(UH4::UH4_Cons(v2, v4))
        }
        UH4::UH4_Nil => {
            s_v1
        }
    }
}
fn method79(mut v0: Rc<UH4>, mut v1: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH4::UH4_Cons(v2, v3) => {
                let mut v2: US5 = v2;
                let mut v3: Rc<UH4> = v3;
                let s_v4: Rc<UH4> = Rc::new(UH4::UH4_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH4::UH4_Nil => {
                return v1;
            }
        }
    }
}
fn weight_value_87(mut v0: i32) -> i32 {
    v0
}
fn run_point_93(mut c_v0: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c_v0);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c_v0 == 45i32;
        v2
    };
    let mut v5: bool = if v3 {
        true
    } else {
        let mut v4: bool = c_v0 == 95i32;
        v4
    };
    if v5 {
        true
    } else {
        let mut v6: bool = c_v0 == 46i32;
        v6
    }
}
fn closure13() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        run_point_93(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method98(mut v0: Rc<UH3>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(_, v3) => {
                let mut v3: Rc<UH3> = v3;
                let s_v4: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn method97(mut v0: Rc<UH7>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let mut v2: Rc<UH3> = v2;
                let mut v3: Rc<UH7> = v3;
                let s_v4: i32 = 0i32;
                let mut v5: i32 = method98(v2, s_v4);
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
fn method99(mut v0: Rc<UH7>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(_, v3) => {
                let mut v3: Rc<UH7> = v3;
                let s_v4: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn span_96(mut v0: Rc<UH7>) -> i32 {
    let s_v1: i32 = 0i32;
    let mut v2: i32 = method99(v0.clone(), s_v1);
    let s_v3: i32 = v2.wrapping_sub(1i32);
    method97(v0, s_v3)
}
fn method101(mut v0: Rc<UH7>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(p_v2, v3) => {
                let p_v2: Rc<UH3> = p_v2;
                let mut v3: Rc<UH7> = v3;
                let mut v4: bool = &*a_v1 == "";
                let mut s_v9: Rc<str> = if v4 {
                    written_of_65(p_v2)
                } else {
                    let b_v7: Rc<str> = written_of_65(p_v2);
                    let mut v8: Rc<str> = string_concat(&[&*a_v1, ".", &*b_v7]);
                    v8
                };
                (v0, a_v1) = (v3, s_v9);
                continue;
            }
            UH7::UH7_Nil => {
                return a_v1;
            }
        }
    }
}
fn written_dotted_100(mut v0: Rc<UH7>) -> Rc<str> {
    let s_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method101(v0, s_v1)
}
fn counted_95(mut v0: i32, mut v1: i32, mut v2: Rc<UH6>, mut v3: i32, mut ps_v4: Rc<UH7>) -> (i32, i32, Rc<UH6>) {
    let mut v5: i32 = v0.wrapping_add(1i32);
    let mut v6: i32 = span_96(ps_v4.clone());
    let mut v7: i32 = v1.wrapping_add(v6);
    let mut v8: Rc<str> = written_dotted_100(ps_v4);
    let mut v9: Rc<UH6> = Rc::new(UH6::UH6_Cons(v3, v8, v2));
    (v5, v7, v9)
}
fn method103(mut v0: Rc<UH7>, mut v1: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(v2, v3) => {
                let mut v2: Rc<UH3> = v2;
                let mut v3: Rc<UH7> = v3;
                let s_v4: Rc<UH7> = Rc::new(UH7::UH7_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH7::UH7_Nil => {
                return v1;
            }
        }
    }
}
fn dot_parts_102(mut v0: Rc<UH3>, mut v1: Rc<UH3>, mut acc_v2: Rc<UH7>) -> Rc<UH7> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v8, cps_v9) => {
                let mut v8: i32 = v8;
                let cps_v9: Rc<UH3> = cps_v9;
                let v10: bool = v8 == 46i32;
                if v10 {
                    let cur_v11: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                    let s_v12: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                    let mut v13: Rc<UH3> = method59(v1, s_v12);
                    let acc_v14: Rc<UH7> = Rc::new(UH7::UH7_Cons(v13, acc_v2));
                    (v0, v1, acc_v2) = (cps_v9, cur_v11, acc_v14);
                    continue;
                } else {
                    let cur_v16: Rc<UH3> = Rc::new(UH3::UH3_Cons(v8, v1));
                    (v0, v1) = (cps_v9, cur_v16);
                    continue;
                }
            }
            UH3::UH3_Nil => {
                let s_v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                let mut v4: Rc<UH3> = method59(v1, s_v3);
                let mut v5: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
                let s_v6: Rc<UH7> = Rc::new(UH7::UH7_Cons(v4, v5));
                return method103(acc_v2, s_v6);
            }
        }
    }
}
fn nth_106(mut v0: i32, mut v1: Rc<UH7>) -> Rc<UH3> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH7::UH7_Cons(v3, ps_v4) => {
                let mut v3: Rc<UH3> = v3;
                let ps_v4: Rc<UH7> = ps_v4;
                let mut v5: bool = v0 <= 0i32;
                if v5 {
                    return v3;
                } else {
                    let i_v6: i32 = v0.wrapping_sub(1i32);
                    (v0, v1) = (i_v6, ps_v4);
                    continue;
                }
            }
            UH7::UH7_Nil => {
                return { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
            }
        }
    }
}
fn method109(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v3, v4) => {
                let mut v3: i32 = v3;
                let mut v4: Rc<UH3> = v4;
                let s_v6: bool = if v2 {
                    v0(v3)
                } else {
                    false
                };
                (v1, v2) = (v4, s_v6);
                continue;
            }
            UH3::UH3_Nil => {
                return v2;
            }
        }
    }
}
fn all_points_108(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>) -> bool {
    let s_v2: bool = true;
    method109(v0, v1, s_v2)
}
fn closure14() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        ascii_letter_62(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn tld_107(mut p_v0: Rc<UH3>) -> bool {
    let s_v1: i32 = 0i32;
    let n_v2: i32 = method98(p_v0.clone(), s_v1);
    let mut v3: bool = n_v2 >= 2i32;
    let mut v5: bool = if v3 {
        let mut v4: bool = n_v2 <= 63i32;
        v4
    } else {
        false
    };
    if v5 {
        let f_v6: Rc<dyn Fn(i32) -> bool> = closure14();
        all_points_108(f_v6, p_v0)
    } else {
        false
    }
}
fn wide_word_110(mut v0: i32) -> bool {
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
fn link_end_105(mut ps_v0: Rc<UH7>, mut k_v1: i32, mut v2: i32, mut c_v3: i32) -> i32 {
    loop {
        let mut v4: bool = v2 < 2i32;
        if v4 {
            return 0i32;
        } else {
            let i_v5: i32 = v2.wrapping_sub(1i32);
            let p_v6: Rc<UH3> = nth_106(i_v5, ps_v0.clone());
            let mut v7: bool = tld_107(p_v6);
            let mut v12: bool = if v7 {
                let mut v8: bool = v2 < k_v1;
                if v8 {
                    true
                } else {
                    let mut v9: bool = wide_word_110(c_v3);
                    let v10: bool = v9 == false;
                    v10
                }
            } else {
                false
            };
            if v12 {
                return v2;
            } else {
                v2 = i_v5;
                continue;
            }
        }
    }
}
fn last_point_113(mut v0: Rc<UH3>, mut d_v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v2, p_v3) => {
                let mut v2: i32 = v2;
                let p_v3: Rc<UH3> = p_v3;
                match &*p_v3 {
                    UH3::UH3_Nil => {
                        return v2;
                    }
                    _ => {
                        v0 = p_v3;
                        continue;
                    }
                }
            }
            UH3::UH3_Nil => {
                return d_v1;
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
fn label_112(mut p_v0: Rc<UH3>) -> bool {
    let c_v1: i32 = first_point_63(&p_v0);
    let mut v2: bool = ascii_alnum_61(c_v1);
    let mut v6: bool = if v2 {
        let d_v3: i32 = 0i32;
        let c_v4: i32 = last_point_113(p_v0.clone(), d_v3);
        ascii_alnum_61(c_v4)
    } else {
        false
    };
    if v6 {
        let f_v7: Rc<dyn Fn(i32) -> bool> = inner_c15();
        all_points_108(f_v7, p_v0)
    } else {
        false
    }
}
fn leading_labels_111(mut v0: Rc<UH7>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(p_v2, ps_v3) => {
                let p_v2: Rc<UH3> = p_v2;
                let ps_v3: Rc<UH7> = ps_v3;
                let mut v4: bool = label_112(p_v2);
                if v4 {
                    let n_v5: i32 = v1.wrapping_add(1i32);
                    (v0, v1) = (ps_v3, n_v5);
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
fn blocks_link_114(mut c_v0: i32) -> bool {
    let mut v1: bool = wide_word_110(c_v0);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c_v0 == 64i32;
        v2
    };
    if v3 {
        true
    } else {
        let mut v4: bool = c_v0 == 47i32;
        v4
    }
}
fn link_of_104(mut prev_v0: i32, mut ps_v1: Rc<UH7>, mut next_v2: i32) -> i32 {
    let s_v3: i32 = 0i32;
    let k_v4: i32 = method99(ps_v1.clone(), s_v3);
    let n_v5: i32 = 0i32;
    let l_v6: i32 = leading_labels_111(ps_v1.clone(), n_v5);
    let mut v7: bool = blocks_link_114(prev_v0);
    if v7 {
        0i32
    } else {
        let mut v8: i32 = l_v6.wrapping_add(1i32);
        let mut v9: bool = v8 < k_v4;
        let j_v10: i32 = if v9 {
            v8
        } else {
            k_v4
        };
        link_end_105(ps_v1, k_v4, j_v10, next_v2)
    }
}
fn taken_115(mut v0: i32, mut v1: Rc<UH7>) -> Rc<UH7> {
    match Rc::unwrap_or_clone(v1) {
        UH7::UH7_Cons(v2, ps_v3) => {
            let mut v2: Rc<UH3> = v2;
            let ps_v3: Rc<UH7> = ps_v3;
            let mut v4: bool = v0 <= 0i32;
            if v4 {
                { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) }
            } else {
                let j_v6: i32 = v0.wrapping_sub(1i32);
                let mut v7: Rc<UH7> = taken_115(j_v6, ps_v3);
                Rc::new(UH7::UH7_Cons(v2, v7))
            }
        }
        UH7::UH7_Nil => {
            { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) }
        }
    }
}
fn is_tld_118(mut backend_v0: Rc<str>) -> bool {
    let b_v1: Rc<str> = Rc::<str>::from(backend_v0.to_lowercase());
    let key_v3: Rc<str> = string_concat(&["|", &*b_v1, "|"]);
    let s_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|aaa|aarp|abb|abbott|abbvie|abc|able|abogado|abudhabi|ac|academy|accenture|accountant|accountants|aco|actor|ad|ads|adult|ae|aeg|aero|aetna|af|afl|africa|ag|agakhan|agency|ai|aig|airbus|airforce|"); } LIT.with(|lit| lit.clone()) };
    let mut v5: bool = s_v4.contains(&*key_v3);
    if v5 {
        true
    } else {
        let s_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|airtel|akdn|al|alibaba|alipay|allfinanz|allstate|ally|alsace|alstom|am|amazon|americanexpress|americanfamily|amex|amfam|amica|amsterdam|analytics|android|anquan|anz|ao|aol|apartments|app|apple|"); } LIT.with(|lit| lit.clone()) };
        let mut v7: bool = s_v6.contains(&*key_v3);
        if v7 {
            true
        } else {
            let s_v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|aq|aquarelle|ar|arab|aramco|archi|army|arpa|art|arte|as|asda|asia|associates|at|athleta|attorney|au|auction|audi|audible|audio|auspost|author|auto|autos|aw|aws|ax|axa|az|azure|ba|baby|baidu|"); } LIT.with(|lit| lit.clone()) };
            let mut v9: bool = s_v8.contains(&*key_v3);
            if v9 {
                true
            } else {
                let s_v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|banamex|band|bank|bar|barcelona|barclaycard|barclays|barefoot|bargains|baseball|basketball|bauhaus|bayern|bb|bbc|bbt|bbva|bcg|bcn|bd|be|beats|beauty|beer|berlin|best|bestbuy|bet|bf|bg|bh|bharti|bi|"); } LIT.with(|lit| lit.clone()) };
                let mut v11: bool = s_v10.contains(&*key_v3);
                if v11 {
                    true
                } else {
                    let s_v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|bible|bid|bike|bing|bingo|bio|biz|bj|black|blackfriday|blockbuster|blog|bloomberg|blue|bm|bms|bmw|bn|bnpparibas|bo|boats|boehringer|bofa|bom|bond|boo|book|booking|bosch|bostik|boston|bot|boutique|"); } LIT.with(|lit| lit.clone()) };
                    let mut v13: bool = s_v12.contains(&*key_v3);
                    if v13 {
                        true
                    } else {
                        let s_v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|box|br|bradesco|bridgestone|broadway|broker|brother|brussels|bs|bt|build|builders|business|buy|buzz|bv|bw|by|bz|bzh|ca|cab|cafe|cal|call|calvinklein|cam|camera|camp|canon|capetown|capital|"); } LIT.with(|lit| lit.clone()) };
                        let mut v15: bool = s_v14.contains(&*key_v3);
                        if v15 {
                            true
                        } else {
                            let s_v16: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|capitalone|car|caravan|cards|care|career|careers|cars|casa|case|cash|casino|cat|catering|catholic|cba|cbn|cbre|cc|cd|center|ceo|cern|cf|cfa|cfd|cg|ch|chanel|channel|charity|chase|chat|cheap|"); } LIT.with(|lit| lit.clone()) };
                            let v17: bool = s_v16.contains(&*key_v3);
                            if v17 {
                                true
                            } else {
                                let s_v18: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|chintai|christmas|chrome|church|ci|cipriani|circle|cisco|citadel|citi|citic|city|ck|cl|claims|cleaning|click|clinic|clinique|clothing|cloud|club|clubmed|cm|cn|co|coach|codes|coffee|college|"); } LIT.with(|lit| lit.clone()) };
                                let v19: bool = s_v18.contains(&*key_v3);
                                if v19 {
                                    true
                                } else {
                                    let s_v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|cologne|com|commbank|community|company|compare|computer|comsec|condos|construction|consulting|contact|contractors|cooking|cool|coop|corsica|country|coupon|coupons|courses|cpa|cr|credit|"); } LIT.with(|lit| lit.clone()) };
                                    let v21: bool = s_v20.contains(&*key_v3);
                                    if v21 {
                                        true
                                    } else {
                                        let s_v22: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|creditcard|creditunion|cricket|crown|crs|cruise|cruises|cu|cuisinella|cv|cw|cx|cy|cymru|cyou|cz|dad|dance|data|date|dating|datsun|day|dclk|dds|de|deal|dealer|deals|degree|delivery|dell|deloitte|"); } LIT.with(|lit| lit.clone()) };
                                        let v23: bool = s_v22.contains(&*key_v3);
                                        if v23 {
                                            true
                                        } else {
                                            let s_v24: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|delta|democrat|dental|dentist|desi|design|dev|dhl|diamonds|diet|digital|direct|directory|discount|discover|dish|diy|dj|dk|dm|dnp|do|docs|doctor|dog|domains|dot|download|drive|dtv|dubai|dupont|"); } LIT.with(|lit| lit.clone()) };
                                            let v25: bool = s_v24.contains(&*key_v3);
                                            if v25 {
                                                true
                                            } else {
                                                let s_v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|durban|dvag|dvr|dz|earth|eat|ec|eco|edeka|edu|education|ee|eg|email|emerck|energy|engineer|engineering|enterprises|epson|equipment|er|ericsson|erni|es|esq|estate|et|eu|eurovision|eus|events|"); } LIT.with(|lit| lit.clone()) };
                                                let mut v27: bool = s_v26.contains(&*key_v3);
                                                if v27 {
                                                    true
                                                } else {
                                                    let s_v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|exchange|expert|exposed|express|extraspace|fage|fail|fairwinds|faith|family|fan|fans|farm|farmers|fashion|fast|fedex|feedback|ferrari|ferrero|fi|fidelity|fido|film|final|finance|financial|fire|"); } LIT.with(|lit| lit.clone()) };
                                                    let v29: bool = s_v28.contains(&*key_v3);
                                                    if v29 {
                                                        true
                                                    } else {
                                                        let s_v30: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|firestone|firmdale|fish|fishing|fit|fitness|fj|fk|flickr|flights|flir|florist|flowers|fly|fm|fo|foo|food|football|ford|forex|forsale|forum|foundation|fox|fr|free|fresenius|frl|frogans|frontier|"); } LIT.with(|lit| lit.clone()) };
                                                        let v31: bool = s_v30.contains(&*key_v3);
                                                        if v31 {
                                                            true
                                                        } else {
                                                            let s_v32: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|ftr|fujitsu|fun|fund|furniture|futbol|fyi|ga|gal|gallery|gallo|gallup|game|games|gap|garden|gay|gb|gbiz|gd|gdn|ge|gea|gent|genting|george|gf|gg|ggee|gh|gi|gift|gifts|gives|giving|gl|glass|gle|"); } LIT.with(|lit| lit.clone()) };
                                                            let v33: bool = s_v32.contains(&*key_v3);
                                                            if v33 {
                                                                true
                                                            } else {
                                                                let s_v34: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|global|globo|gm|gmail|gmbh|gmo|gmx|gn|godaddy|gold|goldpoint|golf|goodyear|goog|google|gop|got|gov|gp|gq|gr|grainger|graphics|gratis|green|gripe|grocery|group|gs|gt|gu|gucci|guge|guide|guitars|guru|"); } LIT.with(|lit| lit.clone()) };
                                                                let v35: bool = s_v34.contains(&*key_v3);
                                                                if v35 {
                                                                    true
                                                                } else {
                                                                    let s_v36: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|gw|gy|hair|hamburg|hangout|haus|hbo|hdfc|hdfcbank|health|healthcare|help|helsinki|here|hermes|hiphop|hisamitsu|hitachi|hiv|hk|hkt|hm|hn|hockey|holdings|holiday|homedepot|homegoods|homes|"); } LIT.with(|lit| lit.clone()) };
                                                                    let v37: bool = s_v36.contains(&*key_v3);
                                                                    if v37 {
                                                                        true
                                                                    } else {
                                                                        let s_v38: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|homesense|honda|horse|hospital|host|hosting|hot|hotels|hotmail|house|how|hr|hsbc|ht|hu|hughes|hyatt|hyundai|ibm|icbc|ice|icu|id|ie|ieee|ifm|ikano|il|im|imamat|imdb|immo|immobilien|in|inc|"); } LIT.with(|lit| lit.clone()) };
                                                                        let v39: bool = s_v38.contains(&*key_v3);
                                                                        if v39 {
                                                                            true
                                                                        } else {
                                                                            let s_v40: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|industries|infiniti|info|ing|ink|institute|insurance|insure|int|international|intuit|investments|io|ipiranga|iq|ir|irish|is|ismaili|ist|istanbul|it|itau|itv|jaguar|java|jcb|je|jeep|jetzt|jewelry|"); } LIT.with(|lit| lit.clone()) };
                                                                            let v41: bool = s_v40.contains(&*key_v3);
                                                                            if v41 {
                                                                                true
                                                                            } else {
                                                                                let s_v42: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|jio|jll|jm|jmp|jnj|jo|jobs|joburg|jot|joy|jp|jpmorgan|jprs|juegos|kaufen|kddi|ke|kerryhotels|kerryproperties|kfh|kg|kh|ki|kia|kids|kim|kindle|kitchen|kiwi|km|kn|koeln|komatsu|kosher|kp|kpmg|"); } LIT.with(|lit| lit.clone()) };
                                                                                let v43: bool = s_v42.contains(&*key_v3);
                                                                                if v43 {
                                                                                    true
                                                                                } else {
                                                                                    let s_v44: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|kpn|kr|krd|kred|kuokgroup|kw|ky|kyoto|kz|la|lacaixa|lamborghini|lamer|land|landrover|lanxess|lasalle|lat|latino|latrobe|law|lawyer|lb|lc|lds|lease|leclerc|lefrak|legal|lego|lexus|lgbt|li|lidl|"); } LIT.with(|lit| lit.clone()) };
                                                                                    let v45: bool = s_v44.contains(&*key_v3);
                                                                                    if v45 {
                                                                                        true
                                                                                    } else {
                                                                                        let s_v46: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|life|lifeinsurance|lifestyle|lighting|like|lilly|limited|limo|lincoln|link|live|living|lk|llc|llp|loan|loans|locker|locus|lol|london|lotte|lotto|love|lpl|lplfinancial|lr|ls|lt|ltd|ltda|lu|lundbeck|"); } LIT.with(|lit| lit.clone()) };
                                                                                        let v47: bool = s_v46.contains(&*key_v3);
                                                                                        if v47 {
                                                                                            true
                                                                                        } else {
                                                                                            let s_v48: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|luxe|luxury|lv|ly|ma|madrid|maif|maison|makeup|man|management|mango|map|market|marketing|markets|marriott|marshalls|mattel|mba|mc|mckinsey|md|me|med|media|meet|melbourne|meme|memorial|men|menu|"); } LIT.with(|lit| lit.clone()) };
                                                                                            let v49: bool = s_v48.contains(&*key_v3);
                                                                                            if v49 {
                                                                                                true
                                                                                            } else {
                                                                                                let s_v50: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|merck|merckmsd|mg|mh|miami|microsoft|mil|mini|mint|mit|mitsubishi|mk|ml|mlb|mls|mm|mma|mn|mo|mobi|mobile|moda|moe|moi|mom|monash|money|monster|mormon|mortgage|moscow|moto|motorcycles|mov|movie|mp|"); } LIT.with(|lit| lit.clone()) };
                                                                                                let v51: bool = s_v50.contains(&*key_v3);
                                                                                                if v51 {
                                                                                                    true
                                                                                                } else {
                                                                                                    let s_v52: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|mq|mr|ms|msd|mt|mtn|mtr|mu|museum|music|mv|mw|mx|my|mz|na|nab|nagoya|name|navy|nba|nc|ne|nec|net|netbank|netflix|network|neustar|new|news|next|nextdirect|nexus|nf|nfl|ng|ngo|nhk|ni|nico|nike|"); } LIT.with(|lit| lit.clone()) };
                                                                                                    let v53: bool = s_v52.contains(&*key_v3);
                                                                                                    if v53 {
                                                                                                        true
                                                                                                    } else {
                                                                                                        let s_v54: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|nikon|ninja|nissan|nissay|nl|no|nokia|norton|now|nowruz|nowtv|np|nr|nra|nrw|ntt|nu|nyc|nz|obi|observer|office|okinawa|olayan|olayangroup|ollo|om|omega|one|ong|onl|online|ooo|open|oracle|orange|"); } LIT.with(|lit| lit.clone()) };
                                                                                                        let v55: bool = s_v54.contains(&*key_v3);
                                                                                                        if v55 {
                                                                                                            true
                                                                                                        } else {
                                                                                                            let s_v56: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|org|organic|origins|osaka|otsuka|ott|ovh|pa|page|panasonic|paris|pars|partners|parts|party|pay|pccw|pe|pet|pf|pfizer|pg|ph|pharmacy|phd|philips|phone|photo|photography|photos|physio|pics|pictet|"); } LIT.with(|lit| lit.clone()) };
                                                                                                            let mut v57: bool = s_v56.contains(&*key_v3);
                                                                                                            if v57 {
                                                                                                                true
                                                                                                            } else {
                                                                                                                let s_v58: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|pictures|pid|pin|ping|pink|pioneer|pizza|pk|pl|place|play|playstation|plumbing|plus|pm|pn|pnc|pohl|poker|politie|porn|post|pr|praxi|press|prime|pro|prod|productions|prof|progressive|promo|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                let v59: bool = s_v58.contains(&*key_v3);
                                                                                                                if v59 {
                                                                                                                    true
                                                                                                                } else {
                                                                                                                    let s_v60: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|properties|property|protection|pru|prudential|ps|pt|pub|pw|pwc|py|qa|qpon|quebec|quest|racing|radio|re|read|realestate|realtor|realty|recipes|red|redumbrella|rehab|reise|reisen|reit|reliance|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                    let v61: bool = s_v60.contains(&*key_v3);
                                                                                                                    if v61 {
                                                                                                                        true
                                                                                                                    } else {
                                                                                                                        let s_v62: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|ren|rent|rentals|repair|report|republican|rest|restaurant|review|reviews|rexroth|rich|richardli|ricoh|ril|rio|rip|ro|rocks|rodeo|rogers|room|rs|rsvp|ru|rugby|ruhr|run|rw|rwe|ryukyu|sa|saarland|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                        let v63: bool = s_v62.contains(&*key_v3);
                                                                                                                        if v63 {
                                                                                                                            true
                                                                                                                        } else {
                                                                                                                            let s_v64: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|safe|safety|sakura|sale|salon|samsclub|samsung|sandvik|sandvikcoromant|sanofi|sap|sarl|sas|save|saxo|sb|sbi|sbs|sc|scb|schaeffler|schmidt|scholarships|school|schule|schwarz|science|scot|sd|se|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                            let v65: bool = s_v64.contains(&*key_v3);
                                                                                                                            if v65 {
                                                                                                                                true
                                                                                                                            } else {
                                                                                                                                let s_v66: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|search|seat|secure|security|seek|select|sener|services|seven|sew|sex|sexy|sfr|sg|sh|shangrila|sharp|shell|shia|shiksha|shoes|shop|shopping|shouji|show|si|silk|sina|singles|site|sj|sk|ski|skin|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                let v67: bool = s_v66.contains(&*key_v3);
                                                                                                                                if v67 {
                                                                                                                                    true
                                                                                                                                } else {
                                                                                                                                    let s_v68: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|sky|skype|sl|sling|sm|smart|smile|sn|sncf|so|soccer|social|softbank|software|sohu|solar|solutions|song|sony|soy|spa|space|sport|spot|sr|srl|ss|st|stada|staples|star|statebank|statefarm|stc|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                    let v69: bool = s_v68.contains(&*key_v3);
                                                                                                                                    if v69 {
                                                                                                                                        true
                                                                                                                                    } else {
                                                                                                                                        let s_v70: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|stcgroup|stockholm|storage|store|stream|studio|study|style|su|sucks|supplies|supply|support|surf|surgery|suzuki|sv|swatch|swiss|sx|sy|sydney|systems|sz|tab|taipei|talk|taobao|target|tatamotors|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                        let v71: bool = s_v70.contains(&*key_v3);
                                                                                                                                        if v71 {
                                                                                                                                            true
                                                                                                                                        } else {
                                                                                                                                            let s_v72: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|tatar|tattoo|tax|taxi|tc|tci|td|tdk|team|tech|technology|tel|temasek|tennis|teva|tf|tg|th|thd|theater|theatre|tiaa|tickets|tienda|tips|tires|tirol|tj|tjmaxx|tjx|tk|tkmaxx|tl|tm|tmall|tn|to|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                            let v73: bool = s_v72.contains(&*key_v3);
                                                                                                                                            if v73 {
                                                                                                                                                true
                                                                                                                                            } else {
                                                                                                                                                let s_v74: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|today|tokyo|tools|top|toray|toshiba|total|tours|town|toyota|toys|tr|trade|trading|training|travel|travelers|travelersinsurance|trust|trv|tt|tube|tui|tunes|tushu|tv|tvs|tw|tz|ua|ubank|ubs|ug|uk|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                let v75: bool = s_v74.contains(&*key_v3);
                                                                                                                                                if v75 {
                                                                                                                                                    true
                                                                                                                                                } else {
                                                                                                                                                    let s_v76: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|unicom|university|uno|uol|ups|us|uy|uz|va|vacations|vana|vanguard|vc|ve|vegas|ventures|verisign|versicherung|vet|vg|vi|viajes|video|vig|viking|villas|vin|vip|virgin|visa|vision|viva|vivo|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                    let v77: bool = s_v76.contains(&*key_v3);
                                                                                                                                                    if v77 {
                                                                                                                                                        true
                                                                                                                                                    } else {
                                                                                                                                                        let s_v78: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|vlaanderen|vn|vodka|volvo|vote|voting|voto|voyage|vu|wales|walmart|walter|wang|wanggou|watch|watches|weather|weatherchannel|web|webcam|weber|website|wed|wedding|weibo|weir|wf|whoswho|wien|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                        let v79: bool = s_v78.contains(&*key_v3);
                                                                                                                                                        if v79 {
                                                                                                                                                            true
                                                                                                                                                        } else {
                                                                                                                                                            let s_v80: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|wiki|williamhill|win|windows|wine|winners|wme|woodside|work|works|world|wow|ws|wtc|wtf|xbox|xerox|xihuan|xin|xxx|xyz|yachts|yahoo|yamaxun|yandex|ye|yodobashi|yoga|yokohama|you|youtube|yt|yun|za|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                            let v81: bool = s_v80.contains(&*key_v3);
                                                                                                                                                            if v81 {
                                                                                                                                                                true
                                                                                                                                                            } else {
                                                                                                                                                                let s_v82: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("|zappos|zara|zero|zip|zm|zone|zuerich|zw|"); } LIT.with(|lit| lit.clone()) };
                                                                                                                                                                let v83: bool = s_v82.contains(&*key_v3);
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
fn method119(mut v0: Rc<str>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                let s_v6: bool = if v2 {
                    true
                } else {
                    let mut v5: bool = &*v3 == &*v0;
                    v5
                };
                (v1, v2) = (v4, s_v6);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn lower_122(mut v0: i32) -> i32 {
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
fn method121(mut v0: Rc<UH3>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(c_v2, v3) => {
                let c_v2: i32 = c_v2;
                let mut v3: Rc<UH3> = v3;
                let backend_v4: i32 = lower_122(c_v2);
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
                let b_v18: Rc<str> = if v11 {
                    let mut v12: u32 = (backend_v4 as u32);
                    let mut v13: Option<char> = char::from_u32(v12);
                    let backend_v15: char = v13.unwrap();
                    let v16: Rc<str> = Rc::<str>::from(format!("{}", backend_v15));
                    v16
                } else {
                    let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
                    v17
                };
                let s_v19: Rc<str> = string_concat(&[&*a_v1, &*b_v18]);
                (v0, a_v1) = (v3, s_v19);
                continue;
            }
            UH3::UH3_Nil => {
                return a_v1;
            }
        }
    }
}
fn text_of_120(mut v0: Rc<UH3>) -> Rc<str> {
    let s_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method121(v0, s_v1)
}
fn known_117(mut v0: US4, mut p_v1: Rc<UH3>) -> bool {
    let t_v2: Rc<str> = text_of_120(p_v1);
    match v0 {
        US4::US4_Iana => {
            is_tld_118(t_v2)
        }
        US4::US4_Listed(ts_v3) => {
            let ts_v3: Rc<UH0> = ts_v3;
            let s_v4: bool = false;
            method119(t_v2, ts_v3, s_v4)
        }
    }
}
fn method124(mut v0: Rc<UH7>, mut a_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH7::UH7_Cons(p_v2, v3) => {
                let p_v2: Rc<UH3> = p_v2;
                let mut v3: Rc<UH7> = v3;
                let mut v4: bool = &*a_v1 == "";
                let mut s_v9: Rc<str> = if v4 {
                    text_of_120(p_v2)
                } else {
                    let b_v7: Rc<str> = text_of_120(p_v2);
                    let mut v8: Rc<str> = string_concat(&[&*a_v1, ".", &*b_v7]);
                    v8
                };
                (v0, a_v1) = (v3, s_v9);
                continue;
            }
            UH7::UH7_Nil => {
                return a_v1;
            }
        }
    }
}
fn dotted_123(mut v0: Rc<UH7>) -> Rc<str> {
    let s_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    method124(v0, s_v1)
}
fn accepted_116(mut set_v0: US4, mut ps_v1: Rc<UH7>, mut v2: i32) -> bool {
    let i_v3: i32 = v2.wrapping_sub(1i32);
    let last_v4: Rc<UH3> = nth_106(i_v3, ps_v1.clone());
    let mut v5: bool = known_117(set_v0, last_v4.clone());
    let mut v6: bool = v5 == false;
    if v6 {
        false
    } else {
        let mut v7: Rc<str> = dotted_123(ps_v1.clone());
        let mut v8: bool = &*v7 == "t.co";
        if v8 {
            true
        } else {
            let mut s_v9: i32 = 0i32;
            let v10: i32 = method98(last_v4, s_v9);
            let mut v11: bool = v10 != 2i32;
            if v11 {
                true
            } else {
                let i_v12: i32 = v2.wrapping_sub(2i32);
                let mut v13: Rc<UH3> = nth_106(i_v12, ps_v1);
                let s_v14: i32 = 0i32;
                let mut v15: i32 = method98(v13, s_v14);
                let v16: bool = v15 > 2i32;
                v16
            }
        }
    }
}
fn link_count_94(mut tlds_v0: US4, mut prev_v1: i32, mut at_v2: i32, mut cps_v3: Rc<UH3>, mut next_v4: i32, mut n_v5: i32, mut n_v6: i32, mut n_v7: Rc<UH6>) -> (i32, i32, Rc<UH6>) {
    let cur_v8: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let acc_v9: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
    let parts_v10: Rc<UH7> = dot_parts_102(cps_v3, cur_v8, acc_v9);
    let j_v11: i32 = link_of_104(prev_v1, parts_v10.clone(), next_v4);
    let mut v12: bool = j_v11 >= 2i32;
    let mut v15: bool = if v12 {
        let link_v13: Rc<UH7> = taken_115(j_v11, parts_v10.clone());
        accepted_116(tlds_v0, link_v13, j_v11)
    } else {
        false
    };
    let (mut v20, mut v21, mut v22): (i32, i32, Rc<UH6>) = if v15 {
        let link_v16: Rc<UH7> = taken_115(j_v11, parts_v10);
        let (mut v17, mut v18, mut v19): (i32, i32, Rc<UH6>) = counted_95(n_v5, n_v6, n_v7, at_v2, link_v16);
        (v17, v18, v19)
    } else {
        (n_v5, n_v6, n_v7)
    };
    (v20, v21, v22)
}
fn through_run_92(mut tlds_v0: US4, mut prev_v1: i32, mut at_v2: i32, mut cps_v3: Rc<UH3>, mut n_v4: i32, mut n_v5: i32, mut n_v6: Rc<UH6>) -> (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) {
    let f_v7: Rc<dyn Fn(i32) -> bool> = closure13();
    let acc_v8: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut s_v9, mut s_v10): (Rc<UH3>, Rc<UH3>) = run_while_58(f_v7, cps_v3, acc_v8);
    let next_v11: i32 = first_point_63(&s_v10);
    let (mut counts_v12, mut counts_v13, mut counts_v14): (i32, i32, Rc<UH6>) = link_count_94(tlds_v0, prev_v1, at_v2, s_v9.clone(), next_v11, n_v4, n_v5, n_v6);
    let s_v15: i32 = 0i32;
    let v16: i32 = method98(s_v9, s_v15);
    let v17: i32 = at_v2.wrapping_add(v16);
    (46i32, v17, s_v10, counts_v12, counts_v13, counts_v14)
}
fn stepped_91(mut tlds_v0: US4, mut c_v1: i32, mut c_v2: i32, mut c_v3: Rc<UH3>, mut c_v4: i32, mut c_v5: i32, mut c_v6: Rc<UH6>, mut c_v7: i32, mut v8: Rc<UH3>) -> (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) {
    let mut v9: bool = run_point_93(c_v7);
    let (mut v17, mut v18, mut v19, mut v20, mut v21, mut v22): (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) = if v9 {
        let (mut v10, mut v11, mut v12, mut v13, mut v14, mut v15): (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) = through_run_92(tlds_v0, c_v1, c_v2, c_v3, c_v4, c_v5, c_v6);
        (v10, v11, v12, v13, v14, v15)
    } else {
        let v16: i32 = c_v2.wrapping_add(1i32);
        (c_v7, v16, v8, c_v4, c_v5, c_v6)
    };
    (v17, v18, v19, v20, v21, v22)
}
fn link_totals_of_90(mut tlds_v0: US4, mut c_v1: i32, mut c_v2: i32, mut c_v3: Rc<UH3>, mut c_v4: i32, mut c_v5: i32, mut c_v6: Rc<UH6>) -> (i32, i32, Rc<UH6>) {
    loop {
        match &*c_v3 {
            UH3::UH3_Nil => {
                return (c_v4, c_v5, c_v6);
            }
            _ => {
                match &*c_v3 {
                    UH3::UH3_Cons(x_v7, more_v8) => {
                        let x_v7: i32 = *x_v7;
                        let more_v8: Rc<UH3> = more_v8.clone();
                        let (mut c_v9, mut c_v10, mut c_v11, mut c_v12, mut c_v13, mut c_v14): (i32, i32, Rc<UH3>, i32, i32, Rc<UH6>) = stepped_91(tlds_v0.clone(), c_v1, c_v2, c_v3, c_v4, c_v5, c_v6, x_v7, more_v8);
                        (c_v1, c_v2, c_v3, c_v4, c_v5, c_v6) = (c_v9, c_v10, c_v11, c_v12, c_v13, c_v14);
                        continue;
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
fn links_in_89(mut tlds_v0: US4, mut c_v1: Rc<UH3>) -> (i32, i32, Rc<UH6>) {
    let c_v2: i32 = -1i32;
    let c_v3: i32 = 0i32;
    let c_v4: i32 = 0i32;
    let c_v5: i32 = 0i32;
    let c_v6: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let (mut v7, mut v8, mut v9): (i32, i32, Rc<UH6>) = link_totals_of_90(tlds_v0, c_v2, c_v3, c_v1, c_v4, c_v5, c_v6);
    (v7, v8, v9)
}
fn code_weight_126(mut v0: i32) -> i32 {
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
fn points_weight_125(mut v0: Rc<UH3>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(c_v2, cs_v3) => {
                let c_v2: i32 = c_v2;
                let cs_v3: Rc<UH3> = cs_v3;
                let mut v4: i32 = code_weight_126(c_v2);
                let n_v5: i32 = v1.wrapping_add(v4);
                (v0, v1) = (cs_v3, n_v5);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn link_weight_127() -> i32 {
    23i32
}
fn text_weight_88(mut tlds_v0: US4, mut backend_v1: Rc<str>) -> i32 {
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v1).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let x_v5: i32 = ((backend_v4) as i32);
    let i_v6: i32 = 0i32;
    let acc_v7: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let cps_v8: Rc<UH3> = method56(backend_v3, x_v5, i_v6, acc_v7);
    let (mut n_v9, mut n_v10, mut n_v11): (i32, i32, Rc<UH6>) = links_in_89(tlds_v0, cps_v8.clone());
    let n_v12: i32 = 0i32;
    let mut v13: i32 = points_weight_125(cps_v8, n_v12);
    let mut v14: i32 = v13.wrapping_sub(n_v10);
    let mut v15: i32 = link_weight_127();
    let v16: i32 = v15.wrapping_mul(n_v9);
    let v17: i32 = v14.wrapping_add(v16);
    v17
}
fn weight_of_86(mut tlds_v0: US4, mut s_v1: Rc<str>) -> i32 {
    let mut v2: i32 = text_weight_88(tlds_v0, s_v1);
    weight_value_87(v2)
}
fn method85(mut tlds_v0: US4, mut v1: Rc<UH0>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(text_v3, v4) => {
                let text_v3: Rc<str> = text_v3;
                let mut v4: Rc<UH0> = v4;
                let mut v5: i32 = weight_of_86(tlds_v0.clone(), text_v3.clone());
                let mut v6: bool = v5 > v2;
                let s_v8: i32 = if v6 {
                    weight_of_86(tlds_v0.clone(), text_v3)
                } else {
                    v2
                };
                (v1, v2) = (v4, s_v8);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn heaviest_84(mut v0: US4, mut v1: Rc<UH0>) -> i32 {
    let s_v2: i32 = 0i32;
    method85(v0, v1, s_v2)
}
fn flat_weight_129(mut tlds_v0: US4, mut text_v1: Rc<str>, mut texts_v2: Rc<UH0>) -> i32 {
    let mut v3: i32 = weight_of_86(tlds_v0.clone(), text_v1);
    let mut v4: i32 = heaviest_84(tlds_v0, texts_v2);
    let mut v5: i32 = v3.wrapping_add(v4);
    v5
}
fn method134(mut v0: Rc<UH8>, mut v1: Rc<UH8>) -> Rc<UH8> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH8::UH8_Cons(v2, v3, v4) => {
                let mut v2: Rc<str> = v2;
                let mut v3: Rc<UH0> = v3;
                let mut v4: Rc<UH8> = v4;
                let s_v5: Rc<UH8> = Rc::new(UH8::UH8_Cons(v2, v3, v1));
                (v0, v1) = (v4, s_v5);
                continue;
            }
            UH8::UH8_Nil => {
                return v1;
            }
        }
    }
}
fn done_tables_133(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>, mut v2: Rc<UH8>) -> (Rc<UH0>, Rc<UH8>) {
    let mut v3: Rc<UH0> = method33(v0, s_v1);
    let s_v4: Rc<UH8> = { thread_local!{ static CASE: Rc<UH8> = Rc::new(UH8::UH8_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH8> = method134(v2, s_v4);
    (v3, v5)
}
fn table_head_136(mut backend_v0: Rc<str>) -> bool {
    let t_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("backend_switch"); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = t_v1.starts_with(&*v2);
    let mut v6: bool = if v3 {
        let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
        let mut v5: bool = t_v1.ends_with(&*v4);
        v5
    } else {
        false
    };
    if v6 {
        true
    } else {
        let search_v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("run_target"); } LIT.with(|lit| lit.clone()) };
        let mut v8: bool = t_v1.starts_with(&*search_v7);
        if v8 {
            let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\|"); } LIT.with(|lit| lit.clone()) };
            let v10: bool = t_v1.ends_with(&*v9);
            v10
        } else {
            false
        }
    }
}
fn table_split_135(mut v0: Rc<UH0>, mut v1: Rc<UH0>) -> US10 {
    loop {
        match &*v1 {
            UH0::UH0_Cons(l_v3, lines_v4) => {
                let l_v3: Rc<str> = l_v3.clone();
                let lines_v4: Rc<UH0> = lines_v4.clone();
                let mut v5: bool = table_head_136(l_v3.clone());
                if v5 {
                    let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                    let mut v7: Rc<UH0> = method37(v0, s_v6);
                    return US10::US10_Some(v7, v1);
                } else {
                    let before_v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(l_v3, v0));
                    (v0, v1) = (before_v9, lines_v4);
                    continue;
                }
            }
            UH0::UH0_Nil => {
                return US10::US10_None;
            }
        }
    }
}
fn method143(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method143(v3, s_v1);
            let mut v5: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v6: bool = &*v5 != "";
            if v6 {
                Rc::new(UH0::UH0_Cons(backend_v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn non_blank_142(mut v0: Rc<UH0>) -> Rc<UH0> {
    let s_v1: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method143(v0, s_v1)
}
fn method146(mut v0: Rc<dyn Fn(Rc<str>) -> bool>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(v3, v4) => {
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH0> = v4;
                let s_v6: bool = if v2 {
                    v0(v3)
                } else {
                    false
                };
                (v1, v2) = (v4, s_v6);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn all_of_145(mut v0: Rc<dyn Fn(Rc<str>) -> bool>, mut v1: Rc<UH0>) -> bool {
    let s_v2: bool = true;
    method146(v0, v1, s_v2)
}
fn method151(mut backend_v0: Rc<str>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(backend_v3, v4) => {
                let backend_v3: Rc<str> = backend_v3;
                let mut v4: Rc<UH0> = v4;
                let s_v6: bool = if v2 {
                    true
                } else {
                    let mut v5: bool = backend_v0.contains(&*backend_v3);
                    v5
                };
                (v1, v2) = (v4, s_v6);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn contains_any_150(mut v0: Rc<UH0>, mut v1: Rc<str>) -> bool {
    let s_v2: bool = false;
    method151(v1, v0, s_v2)
}
fn plain_call_149(mut backend_v0: Rc<str>) -> bool {
    let mut v1: bool = &*backend_v0 != "";
    let mut v5: bool = if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v3: bool = backend_v0.starts_with(&*v2);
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
        let parts_v18: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v17));
        let v19: bool = contains_any_150(parts_v18, backend_v0);
        let mut v20: bool = v19 == false;
        v20
    } else {
        false
    }
}
fn typed_open_152() -> Rc<str> {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" = (\\ () => "); } LIT.with(|lit| lit.clone()) };
    v0
}
fn method153(mut v0: Option<usize>) -> Option<usize> {
    v0
}
fn closure17() -> Rc<dyn Fn((usize)) -> i32> {
    thread_local!{ static CLOSURE: Rc<dyn Fn((usize)) -> i32> = Rc::new(move |mut v0: (usize)| -> i32 {
        let mut v1: usize = (v0);
        let mut v2: i32 = ((v1) as i32);
        v2
    }); } CLOSURE.with(|closure| closure.clone())
}
fn method156(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH3::UH3_Cons(v3, v4) => {
                let mut v3: i32 = v3;
                let mut v4: Rc<UH3> = v4;
                let s_v6: bool = if v2 {
                    v0(v3)
                } else {
                    false
                };
                (v1, v2) = (v4, s_v6);
                continue;
            }
            UH3::UH3_Nil => {
                return v2;
            }
        }
    }
}
fn all_of_155(mut v0: Rc<dyn Fn(i32) -> bool>, mut v1: Rc<UH3>) -> bool {
    let s_v2: bool = true;
    method156(v0, v1, s_v2)
}
fn capital_word_154(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let x_v4: i32 = ((backend_v3) as i32);
    let i_v5: i32 = 0i32;
    let acc_v6: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x_v4, i_v5, acc_v6);
    match Rc::unwrap_or_clone(v7) {
        UH3::UH3_Cons(v8, xs_v9) => {
            let mut v8: i32 = v8;
            let xs_v9: Rc<UH3> = xs_v9;
            let v10: bool = v8 >= 65i32;
            let mut v12: bool = if v10 {
                let mut v11: bool = v8 <= 90i32;
                v11
            } else {
                false
            };
            if v12 {
                let f_v13: Rc<dyn Fn(i32) -> bool> = closure14();
                all_of_155(f_v13, xs_v9)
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
fn typed_close_158(mut backend_v0: Rc<str>) -> i32 {
    let x_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(") : "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.rfind(&*x_v1);
    let x_v3: Option<usize> = method153(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure18();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let mut v7: i32 = v5.unwrap_or(-1i32);
    v7
}
fn typed_body_157(mut backend_v0: Rc<str>) -> Rc<str> {
    let backend_v1: Rc<str> = typed_open_152();
    let backend_v2: Option<usize> = backend_v0.find(&*backend_v1);
    let x_v3: Option<usize> = method153(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let mut v7: i32 = v5.unwrap_or(-1i32);
    let from_v8: i32 = v7.wrapping_add(12i32);
    let mut v9: i32 = typed_close_158(backend_v0.clone());
    let v10: bool = v9 > from_v8;
    if v10 {
        let mut v11: i32 = typed_close_158(backend_v0.clone());
        let backend_v12: i32 = v11.wrapping_sub(from_v8);
        let x_v13: usize = ((from_v8) as usize);
        let backend_v14: i32 = from_v8.wrapping_add(backend_v12);
        let x_v15: usize = ((backend_v14) as usize);
        let v16: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v13..x_v15]);
        v16
    } else {
        let v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v17
    }
}
fn typed_arm_148(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<str> = typed_open_152();
    let backend_v2: Option<usize> = backend_v0.find(&*backend_v1);
    let x_v3: Option<usize> = method153(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let at_v7: i32 = v5.unwrap_or(-1i32);
    let mut v8: bool = at_v7 > 0i32;
    let mut v13: bool = if v8 {
        let x_v9: usize = ((0i32) as usize);
        let x_v10: usize = ((at_v7) as usize);
        let w_v11: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v9..x_v10]);
        capital_word_154(w_v11)
    } else {
        false
    };
    let v16: bool = if v13 {
        let call_v14: Rc<str> = typed_body_157(backend_v0.clone());
        plain_call_149(call_v14)
    } else {
        false
    };
    if v16 {
        let v17: i32 = typed_close_158(backend_v0.clone());
        let at_v18: i32 = v17.wrapping_add(4i32);
        let call_v19: Rc<str> = tail_after_53(at_v18, backend_v0);
        plain_call_149(call_v19)
    } else {
        false
    }
}
fn bare_arm_159(mut backend_v0: Rc<str>) -> bool {
    let search_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" = \\ () => "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.find(&*search_v1);
    let x_v3: Option<usize> = method153(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let at_v7: i32 = v5.unwrap_or(-1i32);
    let mut v8: bool = at_v7 > 0i32;
    let mut v13: bool = if v8 {
        let x_v9: usize = ((0i32) as usize);
        let x_v10: usize = ((at_v7) as usize);
        let w_v11: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v9..x_v10]);
        capital_word_154(w_v11)
    } else {
        false
    };
    if v13 {
        let at_v14: i32 = at_v7.wrapping_add(11i32);
        let call_v15: Rc<str> = tail_after_53(at_v14, backend_v0);
        plain_call_149(call_v15)
    } else {
        false
    }
}
fn switch_arm_147(mut backend_v0: Rc<str>) -> bool {
    let arm_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: i32 = (backend_v0.len() as i32);
    let mut v3: bool = v2 <= 120i32;
    if v3 {
        let mut v4: bool = bare_arm_159(arm_v1.clone());
        if v4 {
            true
        } else {
            typed_arm_148(arm_v1)
        }
    } else {
        false
    }
}
fn closure16() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        switch_arm_147(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn switch_head_144(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>, mut body_v2: Rc<UH0>) -> bool {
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
        let mut v11: bool = match &*body_v2 {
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
        let f_v14: Rc<dyn Fn(Rc<str>) -> bool> = closure16();
        all_of_145(f_v14, body_v2)
    } else {
        false
    }
}
fn method160(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method160(v3, s_v1);
            let mut v5: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            Rc::new(UH0::UH0_Cons(v5, v4))
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn switch_shape_141(mut t_v0: Rc<str>, mut lines_v1: Rc<UH0>) -> US11 {
    let mut v2: Rc<UH0> = non_blank_142(lines_v1);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = method37(v2, s_v3);
    match Rc::unwrap_or_clone(v4) {
        UH0::UH0_Cons(closing_v5, v6) => {
            let closing_v5: Rc<str> = closing_v5;
            let mut v6: Rc<UH0> = v6;
            let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let arms_v8: Rc<UH0> = method37(v6.clone(), s_v7);
            let mut v9: bool = switch_head_144(t_v0.clone(), closing_v5, arms_v8);
            if v9 {
                let s_v10: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let mut v11: Rc<UH0> = method37(v6, s_v10);
                let s_v12: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let mut v13: Rc<UH0> = method160(v11, s_v12);
                US11::US11_Flat(t_v0, v13)
            } else {
                US11::US11_NotFlat
            }
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn flat_switch_140(mut v0: &Rc<UH0>) -> US11 {
    match &**v0 {
        UH0::UH0_Cons(backend_v2, rest_v3) => {
            let backend_v2: Rc<str> = backend_v2.clone();
            let rest_v3: Rc<UH0> = rest_v3.clone();
            let t_v4: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            switch_shape_141(t_v4, rest_v3)
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn run_target_head_163(mut backend_v0: Rc<str>) -> bool {
    let search_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("run_target_args"); } LIT.with(|lit| lit.clone()) };
    let mut v2: bool = backend_v0.starts_with(&*search_v1);
    let mut v5: bool = if v2 {
        true
    } else {
        let search_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("run_target "); } LIT.with(|lit| lit.clone()) };
        let mut v4: bool = backend_v0.starts_with(&*search_v3);
        v4
    };
    if v5 {
        let search_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\|"); } LIT.with(|lit| lit.clone()) };
        let mut v7: bool = backend_v0.ends_with(&*search_v6);
        v7
    } else {
        false
    }
}
fn target_call_165(mut backend_v0: Rc<str>) -> bool {
    let search_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" => "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.find(&*search_v1);
    let x_v3: Option<usize> = method153(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let b_v7: i32 = v5.unwrap_or(-1i32);
    let mut v8: bool = b_v7 > 0i32;
    let mut v15: bool = if v8 {
        let x_v9: usize = ((0i32) as usize);
        let x_v10: usize = ((b_v7) as usize);
        let backend_v11: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v9..x_v10]);
        let search_v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("="); } LIT.with(|lit| lit.clone()) };
        let mut v13: bool = backend_v11.contains(&*search_v12);
        let mut v14: bool = v13 == false;
        v14
    } else {
        false
    };
    if v15 {
        let at_v16: i32 = b_v7.wrapping_add(4i32);
        let call_v17: Rc<str> = tail_after_53(at_v16, backend_v0);
        plain_call_149(call_v17)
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
fn identifier_167(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let x_v4: i32 = ((backend_v3) as i32);
    let i_v5: i32 = 0i32;
    let acc_v6: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x_v4, i_v5, acc_v6);
    match Rc::unwrap_or_clone(v7) {
        UH3::UH3_Cons(c_v8, xs_v9) => {
            let c_v8: i32 = c_v8;
            let xs_v9: Rc<UH3> = xs_v9;
            let v10: bool = ascii_letter_62(c_v8);
            let mut v12: bool = if v10 {
                true
            } else {
                let mut v11: bool = c_v8 == 95i32;
                v11
            };
            if v12 {
                let f_v13: Rc<dyn Fn(i32) -> bool> = closure21();
                all_of_155(f_v13, xs_v9)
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
        identifier_167(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn arm_names_ok_166(mut backend_v0: Rc<str>, mut backend_v1: i32) -> bool {
    let mut v2: bool = backend_v1 > 0i32;
    if v2 {
        let f_v3: Rc<dyn Fn(Rc<str>) -> bool> = closure20();
        let separator_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let x_v5: usize = ((0i32) as usize);
        let x_v6: usize = ((backend_v1) as usize);
        let s_v7: Rc<str> = Rc::<str>::from(&(backend_v0)[x_v5..x_v6]);
        let xs_v8: Rc<UH0> = split_list_36(separator_v4, s_v7);
        all_of_145(f_v3, xs_v8)
    } else {
        false
    }
}
fn run_target_arm_164(mut backend_v0: Rc<str>) -> bool {
    let arm_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let at_v2: i32 = 2i32;
    let rest_v3: Rc<str> = tail_after_53(at_v2, arm_v1.clone());
    let search_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" => \\ "); } LIT.with(|lit| lit.clone()) };
    let backend_v5: Option<usize> = rest_v3.find(&*search_v4);
    let x_v6: Option<usize> = method153(backend_v5);
    let mut v7: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v8: Option<i32> = x_v6.map(|x| v7(x));
    let a_v10: i32 = v8.unwrap_or(-1i32);
    let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("| "); } LIT.with(|lit| lit.clone()) };
    let mut v12: bool = arm_v1.starts_with(&*v11);
    let mut v14: bool = if v12 {
        arm_names_ok_166(rest_v3.clone(), a_v10)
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
        let at_v18: i32 = a_v10.wrapping_add(6i32);
        let params_call_v19: Rc<str> = tail_after_53(at_v18, rest_v3);
        target_call_165(params_call_v19)
    } else {
        false
    }
}
fn closure19() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        run_target_arm_164(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn run_target_shape_162(mut t_v0: Rc<str>, mut body_v1: Rc<UH0>) -> US11 {
    let mut v2: bool = run_target_head_163(t_v0.clone());
    let mut v5: bool = if v2 {
        let mut v3: bool = match &*body_v1 {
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
        let f_v6: Rc<dyn Fn(Rc<str>) -> bool> = closure19();
        all_of_145(f_v6, body_v1.clone())
    } else {
        false
    };
    if v8 {
        let mut s_v9: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v10: Rc<UH0> = method160(body_v1, s_v9);
        US11::US11_Flat(t_v0, v10)
    } else {
        US11::US11_NotFlat
    }
}
fn flat_run_target_161(mut v0: &Rc<UH0>) -> US11 {
    match &**v0 {
        UH0::UH0_Cons(backend_v2, lines_v3) => {
            let backend_v2: Rc<str> = backend_v2.clone();
            let lines_v3: Rc<UH0> = lines_v3.clone();
            let t_v4: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let arms_v5: Rc<UH0> = non_blank_142(lines_v3);
            run_target_shape_162(t_v4, arms_v5)
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn table_shape_139(mut backend_v0: Rc<str>, mut v1: Rc<UH0>) -> US11 {
    let backend_v2: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("backend_switch"); } LIT.with(|lit| lit.clone()) };
    let mut v4: bool = backend_v2.starts_with(&*v3);
    if v4 {
        let body_v5: Rc<UH0> = Rc::new(UH0::UH0_Cons(backend_v0, v1));
        flat_switch_140(&body_v5)
    } else {
        let body_v7: Rc<UH0> = Rc::new(UH0::UH0_Cons(backend_v0, v1));
        flat_run_target_161(&body_v7)
    }
}
fn shaped_step_168(mut v0: Rc<UH0>, mut v1: Rc<UH8>, mut v2: Rc<str>, mut v3: Rc<UH0>, mut v4: US11) -> (Rc<UH0>, Rc<UH8>) {
    match v4 {
        US11::US11_Flat(v5, v6) => {
            let mut v5: Rc<str> = v5;
            let mut v6: Rc<UH0> = v6;
            let mut v7: Rc<UH8> = Rc::new(UH8::UH8_Cons(v5, v6, v1));
            (v0, v7)
        }
        US11::US11_NotFlat => {
            let s_v8: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3));
            let mut v9: Rc<UH0> = method33(v0, s_v8);
            (v9, v1)
        }
    }
}
fn stepped_138(mut kept_v0: Rc<UH0>, mut flats_v1: Rc<UH8>, mut head_v2: Rc<str>, mut rows_v3: Rc<UH0>, mut v4: Rc<UH0>) -> (Rc<UH0>, Rc<UH8>, Rc<UH0>) {
    let shape_v5: US11 = table_shape_139(head_v2.clone(), rows_v3.clone());
    let (mut v6, mut v7): (Rc<UH0>, Rc<UH8>) = shaped_step_168(kept_v0, flats_v1, head_v2, rows_v3, shape_v5);
    (v6, v7, v4)
}
fn method170(mut v0: Rc<str>, mut v1: i32, mut v2: i32) -> i32 {
    loop {
        let mut v3: bool = v2 >= v1;
        if v3 {
            return v1;
        } else {
            let mut v4: u8 = v0.clone().as_bytes()[v2 as usize];
            let mut v5: bool = v4 == b' ';
            if v5 {
                let i_v6: i32 = v2.wrapping_add(1i32);
                v2 = i_v6;
                continue;
            } else {
                return v2;
            }
        }
    }
}
fn indent_of_169(mut backend_v0: Rc<str>) -> i32 {
    let len_v1: i32 = (backend_v0.clone().len() as i32);
    let i_v2: i32 = 0i32;
    let backend_v3: i32 = method170(backend_v0.clone(), len_v1, i_v2);
    let backend_v4: i32 = len_v1.wrapping_sub(1i32);
    let mut v5: Rc<str> = string_slice(&backend_v0, backend_v3 as i64, backend_v4 as i64);
    let mut v6: i32 = (v5.len() as i32);
    let mut v7: i32 = len_v1.wrapping_sub(v6);
    v7
}
fn closes_table_173(mut v0: i32, mut backend_v1: Rc<str>) -> bool {
    let mut v2: Rc<str> = Rc::<str>::from((backend_v1).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v3: bool = &*v2 == "}";
    if v3 {
        let mut v4: i32 = indent_of_169(backend_v1);
        let mut v5: bool = v4 == v0;
        v5
    } else {
        false
    }
}
fn table_stop_172(mut depth_v0: i32, mut v1: Rc<UH0>, mut l_v2: Rc<str>, mut v3: Rc<UH0>) -> (Rc<UH0>, Rc<UH0>) {
    let mut v4: bool = closes_table_173(depth_v0, l_v2.clone());
    if v4 {
        let mut v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let s_v6: Rc<UH0> = Rc::new(UH0::UH0_Cons(l_v2, v5));
        let mut v7: Rc<UH0> = method37(v1, s_v6);
        (v7, v3)
    } else {
        let s_v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v9: Rc<UH0> = method37(v1, s_v8);
        let v10: Rc<UH0> = Rc::new(UH0::UH0_Cons(l_v2, v3));
        (v9, v10)
    }
}
fn inside_table_174(mut v0: i32, mut backend_v1: Rc<str>) -> bool {
    let mut v2: Rc<str> = Rc::<str>::from((backend_v1).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v3: bool = &*v2 == "";
    if v3 {
        true
    } else {
        let mut v4: i32 = indent_of_169(backend_v1);
        let mut v5: bool = v4 > v0;
        v5
    }
}
fn table_end_171(mut depth_v0: i32, mut taken_v1: Rc<UH0>, mut v2: Rc<UH0>) -> (Rc<UH0>, Rc<UH0>) {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH0::UH0_Cons(l_v6, lines_v7) => {
                let l_v6: Rc<str> = l_v6;
                let lines_v7: Rc<UH0> = lines_v7;
                let mut v8: bool = inside_table_174(depth_v0, l_v6.clone());
                if v8 {
                    let taken_v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(l_v6, taken_v1));
                    (taken_v1, v2) = (taken_v9, lines_v7);
                    continue;
                } else {
                    return table_stop_172(depth_v0, taken_v1, l_v6, lines_v7);
                }
            }
            UH0::UH0_Nil => {
                let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                let mut v4: Rc<UH0> = method37(taken_v1, s_v3);
                let mut v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
                return (v4, v5);
            }
        }
    }
}
fn table_next_137(mut v0: Rc<UH0>, mut flats_v1: Rc<UH8>, mut s_v2: Rc<UH0>, mut l_v3: Rc<str>, mut lines_v4: Rc<UH0>) -> (Rc<UH0>, Rc<UH8>, Rc<UH0>) {
    let depth_v5: i32 = indent_of_169(l_v3.clone());
    let taken_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let (mut rows_v7, mut rest_v8): (Rc<UH0>, Rc<UH0>) = table_end_171(depth_v5, taken_v6, lines_v4);
    let kept_v9: Rc<UH0> = method33(v0, s_v2);
    stepped_138(kept_v9, flats_v1, l_v3, rows_v7, rest_v8)
}
fn split_tables_132(mut lines_v0: Rc<UH0>, mut frame_v1: Rc<UH0>, mut flats_v2: Rc<UH8>) -> (Rc<UH0>, Rc<UH8>) {
    loop {
        let before_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v4: US10 = table_split_135(before_v3, lines_v0.clone());
        match v4 {
            US10::US10_Some(prefix_v5, v6) => {
                let prefix_v5: Rc<UH0> = prefix_v5;
                let mut v6: Rc<UH0> = v6;
                match Rc::unwrap_or_clone(v6) {
                    UH0::UH0_Cons(head_v7, after_v8) => {
                        let head_v7: Rc<str> = head_v7;
                        let after_v8: Rc<UH0> = after_v8;
                        let (mut fr_v9, mut fl_v10, mut ls_v11): (Rc<UH0>, Rc<UH8>, Rc<UH0>) = table_next_137(frame_v1, flats_v2, prefix_v5, head_v7, after_v8);
                        (lines_v0, frame_v1, flats_v2) = (ls_v11, fr_v9, fl_v10);
                        continue;
                    }
                    _ => {
                        return done_tables_133(frame_v1, lines_v0, flats_v2);
                    }
                }
            }
            _ => {
                return done_tables_133(frame_v1, lines_v0, flats_v2);
            }
        }
    }
}
fn joined_lines_175(mut v0: Rc<UH0>) -> Rc<str> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(a_v2, ls_v3) => {
            let a_v2: Rc<str> = a_v2;
            let ls_v3: Rc<UH0> = ls_v3;
            match &*ls_v3 {
                UH0::UH0_Nil => {
                    a_v2
                }
                _ => {
                    let b_v5: Rc<str> = joined_lines_175(ls_v3);
                    let mut v6: Rc<str> = string_concat(&[&*a_v2, "\n", &*b_v5]);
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
fn flat_part_177(mut tlds_v0: US4, mut v1: i32, mut text_v2: Rc<str>, mut texts_v3: Rc<UH0>) -> i32 {
    let mut v4: i32 = weight_of_86(tlds_v0.clone(), text_v2);
    let mut v5: i32 = v1.wrapping_add(v4);
    let mut v6: i32 = heaviest_84(tlds_v0, texts_v3);
    let mut v7: i32 = v5.wrapping_add(v6);
    v7
}
fn method176(mut v0: US4, mut v1: Rc<UH8>, mut n_v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH8::UH8_Cons(p_v3, p_v4, v5) => {
                let p_v3: Rc<str> = p_v3;
                let p_v4: Rc<UH0> = p_v4;
                let mut v5: Rc<UH8> = v5;
                let s_v6: i32 = flat_part_177(v0.clone(), n_v2, p_v3, p_v4);
                (v1, n_v2) = (v5, s_v6);
                continue;
            }
            UH8::UH8_Nil => {
                return n_v2;
            }
        }
    }
}
fn framed_131(mut tlds_v0: US4, mut ls_v1: Rc<UH0>, mut text_v2: Rc<str>) -> i32 {
    let fr_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let fl_v4: Rc<UH8> = { thread_local!{ static CASE: Rc<UH8> = Rc::new(UH8::UH8_Nil); } CASE.with(|case| case.clone()) };
    let (mut ls_v5, mut v6): (Rc<UH0>, Rc<UH8>) = split_tables_132(ls_v1, fr_v3, fl_v4);
    match &*v6 {
        UH8::UH8_Nil => {
            weight_of_86(tlds_v0, text_v2)
        }
        _ => {
            let text_v8: Rc<str> = joined_lines_175(ls_v5);
            let mut v9: i32 = weight_of_86(tlds_v0.clone(), text_v8);
            let s_v10: i32 = 0i32;
            let mut v11: i32 = method176(tlds_v0, v6, s_v10);
            let mut v12: i32 = v9.wrapping_add(v11);
            v12
        }
    }
}
fn digit_or_suffix_181(mut v0: i32) -> bool {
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
        digit_or_suffix_181(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn result_literal_180(mut backend_v0: Rc<str>) -> bool {
    let mut v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: bool = &*v1 != "";
    if v2 {
        let f_v3: Rc<dyn Fn(i32) -> bool> = closure22();
        let backend_v4: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let backend_v5: Rc<Vec<char>> = Rc::new((&*backend_v4).chars().collect());
        let backend_v6: Rc<Vec<char>> = Rc::new((backend_v5).as_ref().iter().rev().cloned().collect::<Vec<_>>());
        let backend_v7: usize = (backend_v6).len();
        let x_v8: i32 = ((backend_v7) as i32);
        let i_v9: i32 = 0i32;
        let acc_v10: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let xs_v11: Rc<UH3> = method56(backend_v6, x_v8, i_v9, acc_v10);
        all_of_155(f_v3, xs_v11)
    } else {
        false
    }
}
fn export_rows_179(mut v0: Rc<UH0>) -> Rc<UH0> {
    let s_v1: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v2: Rc<UH0> = method37(v0.clone(), s_v1);
    match Rc::unwrap_or_clone(v2) {
        UH0::UH0_Cons(raw_v3, v4) => {
            let raw_v3: Rc<str> = raw_v3;
            let mut v4: Rc<UH0> = v4;
            let mut v5: bool = result_literal_180(raw_v3);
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
fn control_logic_183() -> Rc<UH0> {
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
fn export_row_182(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("export \""); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = backend_v1.starts_with(&*v2);
    if v3 {
        let parts_v4: Rc<UH0> = control_logic_183();
        let mut v5: bool = contains_any_150(parts_v4, backend_v0);
        let mut v6: bool = v5 == false;
        v6
    } else {
        false
    }
}
fn closure23() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        export_row_182(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn flat_exports_178(mut lines_v0: Rc<UH0>) -> US11 {
    let kept_v1: Rc<UH0> = non_blank_142(lines_v0);
    let rows_v2: Rc<UH0> = export_rows_179(kept_v1);
    let mut v3: bool = match &*rows_v2 {
        UH0::UH0_Nil => {
            true
        }
        _ => {
            false
        }
    };
    let mut v4: bool = v3 != true;
    let mut v7: bool = if v4 {
        let f_v5: Rc<dyn Fn(Rc<str>) -> bool> = closure23();
        all_of_145(f_v5, rows_v2.clone())
    } else {
        false
    };
    if v7 {
        let s_v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v9: Rc<UH0> = method160(rows_v2, s_v8);
        let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        US11::US11_Flat(v10, v9)
    } else {
        US11::US11_NotFlat
    }
}
fn exports_or_framed_130(mut tlds_v0: US4, mut body_v1: Rc<UH0>, mut text_v2: Rc<str>) -> i32 {
    let mut v3: US11 = flat_exports_178(body_v1.clone());
    match v3 {
        US11::US11_Flat(_, _) => {
            0i32
        }
        US11::US11_NotFlat => {
            framed_131(tlds_v0, body_v1, text_v2)
        }
    }
}
fn dispatch_arm_187(mut backend_v0: Rc<str>) -> bool {
    let arm_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("| "); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = arm_v1.starts_with(&*v2);
    let mut v6: bool = if v3 {
        let mut v4: i32 = (backend_v0.len() as i32);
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
        let parts_v19: Rc<UH0> = Rc::new(UH0::UH0_Cons(v7, v18));
        let mut v20: bool = contains_any_150(parts_v19, arm_v1);
        let v21: bool = v20 == false;
        v21
    } else {
        false
    }
}
fn closure24() -> Rc<dyn Fn(Rc<str>) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(Rc<str>) -> bool> = Rc::new(move |mut v0: Rc<str>| -> bool {
        dispatch_arm_187(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn dispatch_head_186(mut backend_v0: Rc<str>, mut body_v1: Rc<UH0>) -> bool {
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = backend_v0.starts_with(&*v2);
    let mut v6: bool = if v3 {
        let search_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?|"); } LIT.with(|lit| lit.clone()) };
        let mut v5: bool = backend_v0.ends_with(&*search_v4);
        v5
    } else {
        false
    };
    let mut v9: bool = if v6 {
        let mut v7: bool = match &*body_v1 {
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
        let f_v10: Rc<dyn Fn(Rc<str>) -> bool> = closure24();
        all_of_145(f_v10, body_v1)
    } else {
        false
    }
}
fn dispatch_shape_185(mut t_v0: Rc<str>, mut kept_v1: Rc<UH0>) -> US11 {
    let mut v2: bool = dispatch_head_186(t_v0.clone(), kept_v1.clone());
    if v2 {
        let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let mut v4: Rc<UH0> = method160(kept_v1, s_v3);
        US11::US11_Flat(t_v0, v4)
    } else {
        US11::US11_NotFlat
    }
}
fn flat_dispatch_184(mut v0: &Rc<UH0>) -> US11 {
    match &**v0 {
        UH0::UH0_Cons(backend_v2, lines_v3) => {
            let backend_v2: Rc<str> = backend_v2.clone();
            let lines_v3: Rc<UH0> = lines_v3.clone();
            let t_v4: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let kept_v5: Rc<UH0> = non_blank_142(lines_v3);
            dispatch_shape_185(t_v4, kept_v5)
        }
        UH0::UH0_Nil => {
            US11::US11_NotFlat
        }
    }
}
fn first_flat_188(mut v0: US11, mut v1: US11, mut v2: US11) -> US11 {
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
fn shaped_weight_128(mut tlds_v0: US4, mut body_v1: Rc<UH0>, mut text_v2: Rc<str>) -> i32 {
    let a_v3: US11 = flat_dispatch_184(&body_v1);
    let b_v4: US11 = flat_switch_140(&body_v1);
    let c_v5: US11 = flat_run_target_161(&body_v1);
    let mut v6: US11 = first_flat_188(a_v3, b_v4, c_v5);
    match v6 {
        US11::US11_Flat(h_v7, arms_v8) => {
            let h_v7: Rc<str> = h_v7;
            let arms_v8: Rc<UH0> = arms_v8;
            flat_weight_129(tlds_v0, h_v7, arms_v8)
        }
        US11::US11_NotFlat => {
            exports_or_framed_130(tlds_v0, body_v1, text_v2)
        }
    }
}
enum Group195 {
    M195(Rc<UH3>, Rc<UH3>),
    M196(Rc<UH3>, Rc<UH3>),
}
fn group_195(mut st: Group195) -> US12 {
    loop {
        match st {
            Group195::M195(mut v0, mut v1) => {
                match Rc::unwrap_or_clone(v0) {
                    UH3::UH3_Cons(v3, cps_v4) => {
                        let mut v3: i32 = v3;
                        let cps_v4: Rc<UH3> = cps_v4;
                        let mut v5: bool = v3 == 34i32;
                        if v5 {
                            let mut v6: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                            let s_v7: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v6));
                            let mut v8: Rc<UH3> = method59(v1, s_v7);
                            return US12::US12_Some(v8, cps_v4);
                        } else {
                            let v10: bool = v3 == 92i32;
                            if v10 {
                                let acc_v11: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v1));
                                st = Group195::M196(cps_v4, acc_v11);
                                continue;
                            } else {
                                let acc_v13: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v1));
                                st = Group195::M195(cps_v4, acc_v13);
                                continue;
                            }
                        }
                    }
                    UH3::UH3_Nil => {
                        return US12::US12_None;
                    }
                }
            }
            Group195::M196(mut v0, mut v1) => {
                match Rc::unwrap_or_clone(v0) {
                    UH3::UH3_Cons(v3, cps_v4) => {
                        let mut v3: i32 = v3;
                        let cps_v4: Rc<UH3> = cps_v4;
                        let acc_v5: Rc<UH3> = Rc::new(UH3::UH3_Cons(v3, v1));
                        st = Group195::M195(cps_v4, acc_v5);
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
fn escaped_body_196(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> US12 {
    group_195(Group195::M196(v0, v1))
}
fn quoted_body_195(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> US12 {
    group_195(Group195::M195(v0, v1))
}
fn quoted_at_194(mut v0: i32, mut cps_v1: Rc<UH3>) -> US12 {
    let mut v2: bool = v0 == 34i32;
    if v2 {
        let mut v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let acc_v4: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, v3));
        quoted_body_195(cps_v1, acc_v4)
    } else {
        US12::US12_None
    }
}
fn method198(mut v0: Rc<UH3>, mut s_v1: Rc<UH3>) -> Rc<UH3> {
    match Rc::unwrap_or_clone(v0) {
        UH3::UH3_Cons(v2, v3) => {
            let mut v2: i32 = v2;
            let mut v3: Rc<UH3> = v3;
            let mut v4: Rc<UH3> = method198(v3, s_v1);
            Rc::new(UH3::UH3_Cons(v2, v4))
        }
        UH3::UH3_Nil => {
            s_v1
        }
    }
}
fn kept_piece_197(mut v0: Rc<UH3>, mut v1: Rc<UH3>, mut v2: &Rc<UH3>, mut s_v3: Rc<UH3>, mut v4: Rc<UH7>) -> (Rc<UH3>, Rc<UH7>) {
    let s_v5: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v6: Rc<UH3> = method59(v0, s_v5);
    let mut v7: Rc<UH3> = method198(v6, s_v3);
    let mut v8: Rc<UH7> = Rc::new(UH7::UH7_Cons(v1, v4));
    (v7, v8)
}
fn kept_point_199(mut v0: i32, mut v1: Rc<UH3>, mut v2: Rc<UH7>) -> (Rc<UH3>, Rc<UH7>) {
    let mut v3: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, v1));
    (v3, v2)
}
fn split_literals_193(mut fill_v0: Rc<UH3>, mut v1: Rc<UH3>, mut s_v2: Rc<UH3>, mut s_v3: Rc<UH7>) -> (Rc<UH3>, Rc<UH7>) {
    loop {
        match &*v1 {
            UH3::UH3_Nil => {
                return (s_v2, s_v3);
            }
            _ => {
                match Rc::unwrap_or_clone(v1) {
                    UH3::UH3_Cons(c_v4, rest_v5) => {
                        let c_v4: i32 = c_v4;
                        let rest_v5: Rc<UH3> = rest_v5;
                        let mut v6: US12 = quoted_at_194(c_v4, rest_v5.clone());
                        match &v6 {
                            US12::US12_Some(q_v7, q_v8) => {
                                let q_v7: Rc<UH3> = q_v7.clone();
                                let q_v8: Rc<UH3> = q_v8.clone();
                                let (mut s_v9, mut s_v10): (Rc<UH3>, Rc<UH7>) = kept_piece_197(fill_v0.clone(), q_v7, &q_v8, s_v2, s_v3);
                                (v1, s_v2, s_v3) = (q_v8, s_v9, s_v10);
                                continue;
                            }
                            _ => {
                                match v6 {
                                    US12::US12_None => {
                                        let (mut s_v13, mut s_v14): (Rc<UH3>, Rc<UH7>) = kept_point_199(c_v4, s_v2, s_v3);
                                        (v1, s_v2, s_v3) = (rest_v5, s_v13, s_v14);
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
fn literal_split_of_192(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> (Rc<UH3>, Rc<UH7>) {
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let x_v5: i32 = ((backend_v4) as i32);
    let i_v6: i32 = 0i32;
    let acc_v7: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let fill_v8: Rc<UH3> = method56(backend_v3, x_v5, i_v6, acc_v7);
    let mut backend_v9: Rc<Vec<char>> = Rc::new((&*backend_v1).chars().collect());
    let backend_v10: Rc<Vec<char>> = Rc::new((backend_v9).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v11: usize = (backend_v10).len();
    let x_v12: i32 = ((backend_v11) as i32);
    let i_v13: i32 = 0i32;
    let acc_v14: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let cps_v15: Rc<UH3> = method56(backend_v10, x_v12, i_v13, acc_v14);
    let s_v16: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let s_v17: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
    let (mut v18, mut v19): (Rc<UH3>, Rc<UH7>) = split_literals_193(fill_v8, cps_v15, s_v16, s_v17);
    (v18, v19)
}
fn without_literals_191(mut fill_v0: Rc<str>, mut text_v1: Rc<str>) -> Rc<str> {
    let (mut v2, mut v3): (Rc<UH3>, Rc<UH7>) = literal_split_of_192(fill_v0, text_v1);
    let s_v4: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let p_v5: Rc<UH3> = method59(v2, s_v4);
    written_of_65(p_v5)
}
fn prefix_rest_204(mut v0: Rc<UH3>, mut v1: Rc<UH3>) -> US13 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(v14, name_v15) => {
                let mut v14: i32 = v14;
                let name_v15: Rc<UH3> = name_v15;
                match Rc::unwrap_or_clone(v1) {
                    UH3::UH3_Cons(v16, cps_v17) => {
                        let v16: i32 = v16;
                        let cps_v17: Rc<UH3> = cps_v17;
                        let v18: bool = v14 == v16;
                        if v18 {
                            (v0, v1) = (name_v15, cps_v17);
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
fn name_at_203(mut name_v0: Rc<UH3>, mut c_v1: i32, mut cps_v2: Rc<UH3>) -> US13 {
    let mut v3: bool = word_char_60(c_v1);
    let mut v5: bool = if v3 {
        true
    } else {
        let mut v4: bool = c_v1 == 46i32;
        v4
    };
    let mut v7: bool = if v5 {
        true
    } else {
        let mut v6: bool = c_v1 == 39i32;
        v6
    };
    let guarded_v9: bool = if v7 {
        true
    } else {
        let mut v8: bool = c_v1 == 34i32;
        v8
    };
    if guarded_v9 {
        US13::US13_None
    } else {
        prefix_rest_204(name_v0, cps_v2)
    }
}
fn strip_name_202(mut name_v0: Rc<UH3>, mut prev_v1: i32, mut cps_v2: Rc<UH3>, mut acc_v3: Rc<UH3>) -> Rc<UH3> {
    loop {
        match &*cps_v2 {
            UH3::UH3_Cons(prev_v6, cps_v7) => {
                let prev_v6: i32 = *prev_v6;
                let cps_v7: Rc<UH3> = cps_v7.clone();
                let mut v8: US13 = name_at_203(name_v0.clone(), prev_v1, cps_v2);
                match v8 {
                    US13::US13_None => {
                        let acc_v12: Rc<UH3> = Rc::new(UH3::UH3_Cons(prev_v6, acc_v3));
                        (prev_v1, cps_v2, acc_v3) = (prev_v6, cps_v7, acc_v12);
                        continue;
                    }
                    US13::US13_Some(after_v9) => {
                        let after_v9: Rc<UH3> = after_v9;
                        let prev_v10: i32 = 32i32;
                        (prev_v1, cps_v2) = (prev_v10, after_v9);
                        continue;
                    }
                }
            }
            UH3::UH3_Nil => {
                let s_v4: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
                return method59(acc_v3, s_v4);
            }
        }
    }
}
fn without_name_201(mut backend_v0: Rc<str>, mut backend_v1: Rc<str>) -> Rc<str> {
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v1).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let x_v5: i32 = ((backend_v4) as i32);
    let i_v6: i32 = 0i32;
    let acc_v7: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let name_v8: Rc<UH3> = method56(backend_v3, x_v5, i_v6, acc_v7);
    let prev_v9: i32 = -1i32;
    let backend_v10: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v11: Rc<Vec<char>> = Rc::new((backend_v10).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v12: usize = (backend_v11).len();
    let x_v13: i32 = ((backend_v12) as i32);
    let i_v14: i32 = 0i32;
    let acc_v15: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let cps_v16: Rc<UH3> = method56(backend_v11, x_v13, i_v14, acc_v15);
    let acc_v17: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let p_v18: Rc<UH3> = strip_name_202(name_v8, prev_v9, cps_v16, acc_v17);
    written_of_65(p_v18)
}
fn method200(mut v0: Rc<UH0>, mut text_v1: Rc<str>) -> Rc<str> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(name_v2, v3) => {
                let name_v2: Rc<str> = name_v2;
                let mut v3: Rc<UH0> = v3;
                let s_v4: Rc<str> = without_name_201(text_v1, name_v2);
                (v0, text_v1) = (v3, s_v4);
                continue;
            }
            UH0::UH0_Nil => {
                return text_v1;
            }
        }
    }
}
fn literal_bare_190(mut v0: Rc<UH0>, mut text_v1: Rc<str>) -> Rc<str> {
    let fill_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\"\""); } LIT.with(|lit| lit.clone()) };
    let backend_v3: Rc<str> = without_literals_191(fill_v2, text_v1);
    let s_v4: Rc<str> = Rc::<str>::from((backend_v3).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v5: Rc<str> = method200(v0, s_v4);
    let mut v6: Rc<str> = Rc::<str>::from((backend_v5).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    v6
}
fn method206(mut backend_v0: Rc<str>, mut v1: Rc<UH0>, mut v2: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH0::UH0_Cons(backend_v3, v4) => {
                let backend_v3: Rc<str> = backend_v3;
                let mut v4: Rc<UH0> = v4;
                let s_v6: bool = if v2 {
                    true
                } else {
                    let mut v5: bool = backend_v0.starts_with(&*backend_v3);
                    v5
                };
                (v1, v2) = (v4, s_v6);
                continue;
            }
            UH0::UH0_Nil => {
                return v2;
            }
        }
    }
}
fn starts_with_any_205(mut v0: Rc<UH0>, mut v1: Rc<str>) -> bool {
    let s_v2: bool = false;
    method206(v1, v0, s_v2)
}
fn name_start_208(mut c_v0: i32, mut v1: i32) -> bool {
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
        let mut v7: bool = word_char_60(c_v0);
        let mut v9: bool = if v7 {
            true
        } else {
            let mut v8: bool = c_v0 == 46i32;
            v8
        };
        let mut v11: bool = if v9 {
            true
        } else {
            let v10: bool = c_v0 == 39i32;
            v10
        };
        let mut v13: bool = if v11 {
            true
        } else {
            let mut v12: bool = c_v0 == 34i32;
            v12
        };
        let mut v14: bool = v13 == false;
        v14
    } else {
        false
    }
}
fn stops_application_211(mut v0: i32) -> bool {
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
fn spaced_application_210(mut v0: &Rc<UH3>) -> bool {
    match &**v0 {
        UH3::UH3_Cons(c_v1, _) => {
            let c_v1: i32 = *c_v1;
            let mut v3: bool = stops_application_211(c_v1);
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
fn applies_after_209(mut cps_v0: Rc<UH3>) -> bool {
    let f_v1: Rc<dyn Fn(i32) -> bool> = closure25();
    let acc_v2: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut spaces_v3, mut spaces_v4): (Rc<UH3>, Rc<UH3>) = run_while_58(f_v1, cps_v0.clone(), acc_v2);
    match Rc::unwrap_or_clone(cps_v0) {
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
                    spaced_application_210(&spaces_v4)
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
fn application_in_207(mut prev_v0: i32, mut cps_v1: Rc<UH3>) -> bool {
    loop {
        match &*cps_v1 {
            UH3::UH3_Cons(c_v2, cps_v3) => {
                let c_v2: i32 = *c_v2;
                let cps_v3: Rc<UH3> = cps_v3.clone();
                let mut v4: bool = name_start_208(prev_v0, c_v2);
                if v4 {
                    let (mut w_v5, mut w_v6): (Rc<UH3>, Rc<UH3>) = ident_run_57(cps_v1);
                    let mut v7: bool = applies_after_209(w_v6.clone());
                    if v7 {
                        return true;
                    } else {
                        let prev_v8: i32 = last_point_113(w_v5, c_v2);
                        (prev_v0, cps_v1) = (prev_v8, w_v6);
                        continue;
                    }
                } else {
                    (prev_v0, cps_v1) = (c_v2, cps_v3);
                    continue;
                }
            }
            UH3::UH3_Nil => {
                return false;
            }
        }
    }
}
fn data_literal_189(mut nominals_v0: Rc<UH0>, mut text_v1: Rc<str>) -> bool {
    let bare_v2: Rc<str> = literal_bare_190(nominals_v0, text_v1);
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("{"); } LIT.with(|lit| lit.clone()) };
    let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("["); } LIT.with(|lit| lit.clone()) };
    let mut v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("("); } LIT.with(|lit| lit.clone()) };
    let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(";["); } LIT.with(|lit| lit.clone()) };
    let mut v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v8: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v7));
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v5, v8));
    let v10: Rc<UH0> = Rc::new(UH0::UH0_Cons(v4, v9));
    let prefixes_v11: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v10));
    let mut v12: bool = starts_with_any_205(prefixes_v11, bare_v2.clone());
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
        let parts_v29: Rc<UH0> = Rc::new(UH0::UH0_Cons(v13, v28));
        let v30: bool = contains_any_150(parts_v29, bare_v2.clone());
        let v31: bool = v30 == false;
        v31
    } else {
        false
    };
    if v32 {
        let prev_v33: i32 = -1i32;
        let backend_v34: Rc<Vec<char>> = Rc::new((&*bare_v2).chars().collect());
        let backend_v35: Rc<Vec<char>> = Rc::new((backend_v34).as_ref().iter().rev().cloned().collect::<Vec<_>>());
        let backend_v36: usize = (backend_v35).len();
        let x_v37: i32 = ((backend_v36) as i32);
        let i_v38: i32 = 0i32;
        let acc_v39: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
        let cps_v40: Rc<UH3> = method56(backend_v35, x_v37, i_v38, acc_v39);
        let v41: bool = application_in_207(prev_v33, cps_v40);
        let v42: bool = v41 == false;
        v42
    } else {
        false
    }
}
fn capital_start_215(mut backend_v0: Rc<str>) -> bool {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let x_v4: i32 = ((backend_v3) as i32);
    let i_v5: i32 = 0i32;
    let acc_v6: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x_v4, i_v5, acc_v6);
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
fn applied_216(mut backend_v0: Rc<str>) -> bool {
    let prev_v1: i32 = -1i32;
    let backend_v2: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v3: Rc<Vec<char>> = Rc::new((backend_v2).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v4: usize = (backend_v3).len();
    let x_v5: i32 = ((backend_v4) as i32);
    let i_v6: i32 = 0i32;
    let acc_v7: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let cps_v8: Rc<UH3> = method56(backend_v3, x_v5, i_v6, acc_v7);
    application_in_207(prev_v1, cps_v8)
}
fn bound_vars_only_214(mut backend_v0: Rc<str>) -> bool {
    let t_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v2: bool = &*t_v1 != "";
    let mut v5: bool = if v2 {
        let mut v3: bool = capital_start_215(t_v1.clone());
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
        let parts_v22: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v21));
        let v23: bool = contains_any_150(parts_v22, t_v1.clone());
        let v24: bool = v23 == false;
        v24
    } else {
        false
    };
    let v29: bool = if v25 {
        let mut v26: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
        let mut v27: bool = t_v1.contains(&*v26);
        let mut v28: bool = v27 == false;
        v28
    } else {
        false
    };
    if v29 {
        let v30: bool = applied_216(t_v1);
        let v31: bool = v30 == false;
        v31
    } else {
        false
    }
}
fn scrutinee_line_217(mut backend_v0: Rc<str>) -> bool {
    let t_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let search_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("?= "); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = t_v1.starts_with(&*search_v2);
    let mut v6: bool = if v3 {
        let search_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ?|"); } LIT.with(|lit| lit.clone()) };
        let mut v5: bool = t_v1.ends_with(&*search_v4);
        v5
    } else {
        false
    };
    if v6 {
        let at_v7: i32 = 3i32;
        let mut backend_v8: Rc<str> = tail_after_53(at_v7, t_v1);
        let old_v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ?|"); } LIT.with(|lit| lit.clone()) };
        let new_v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        let backend_v11: Rc<str> = Rc::<str>::from(backend_v8.replace(&*old_v9, &*new_v10));
        let w_v12: Rc<str> = Rc::<str>::from((backend_v11).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        identifier_167(w_v12)
    } else {
        false
    }
}
fn method219(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v2, v3) => {
                let backend_v2: Rc<str> = backend_v2;
                let mut v3: Rc<UH0> = v3;
                let backend_v4: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("| "); } LIT.with(|lit| lit.clone()) };
                let mut v6: bool = backend_v4.starts_with(&*search_v5);
                let s_v8: i32 = if v6 {
                    let mut v7: i32 = v1.wrapping_add(1i32);
                    v7
                } else {
                    v1
                };
                (v0, v1) = (v3, s_v8);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn arm_count_218(mut v0: Rc<UH0>) -> i32 {
    let s_v1: i32 = 0i32;
    method219(v0, s_v1)
}
fn projection_213(mut lines_v0: Rc<UH0>) -> bool {
    let mut v1: Rc<UH0> = non_blank_142(lines_v0);
    match Rc::unwrap_or_clone(v1) {
        UH0::UH0_Cons(l_v2, ls_v3) => {
            let l_v2: Rc<str> = l_v2;
            let ls_v3: Rc<UH0> = ls_v3;
            let arms_v4: Rc<str> = joined_lines_175(ls_v3.clone());
            let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("=>"); } LIT.with(|lit| lit.clone()) };
            let backend_v6: Option<usize> = arms_v4.find(&*search_v5);
            let x_v7: Option<usize> = method153(backend_v6);
            let mut v8: Rc<dyn Fn((usize)) -> i32> = closure17();
            let mut v9: Option<i32> = x_v7.map(|x| v8(x));
            let at_v11: i32 = v9.unwrap_or(-1i32);
            let mut v12: bool = scrutinee_line_217(l_v2);
            let mut v15: bool = if v12 {
                let mut v13: i32 = arm_count_218(ls_v3);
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
                let rhs_v19: Rc<str> = tail_after_53(at_v18, arms_v4);
                bound_vars_only_214(rhs_v19)
            } else {
                false
            }
        }
        UH0::UH0_Nil => {
            false
        }
    }
}
fn constructor_term_220(mut v0: Rc<UH0>, mut text_v1: Rc<str>) -> bool {
    let fill_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\"\""); } LIT.with(|lit| lit.clone()) };
    let backend_v3: Rc<str> = without_literals_191(fill_v2, text_v1);
    let s_v4: Rc<str> = Rc::<str>::from((backend_v3).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let backend_v5: Rc<str> = method200(v0, s_v4);
    let bare_v6: Rc<str> = Rc::<str>::from((backend_v5).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let mut v7: bool = capital_start_215(bare_v6.clone());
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
        let parts_v24: Rc<UH0> = Rc::new(UH0::UH0_Cons(v8, v23));
        let v25: bool = contains_any_150(parts_v24, bare_v6.clone());
        let mut v26: bool = v25 == false;
        v26
    } else {
        false
    };
    if v27 {
        let mut v28: bool = applied_216(bare_v6);
        let v29: bool = v28 == false;
        v29
    } else {
        false
    }
}
fn structural_212(mut nominals_v0: Rc<UH0>, mut body_v1: Rc<UH0>, mut text_v2: Rc<str>) -> bool {
    let mut v3: bool = constructor_term_220(nominals_v0, text_v2);
    if v3 {
        true
    } else {
        projection_213(body_v1)
    }
}
fn method223(mut v0: Rc<UH7>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH7::UH7_Cons(p_v2, v3) => {
            let p_v2: Rc<UH3> = p_v2;
            let mut v3: Rc<UH7> = v3;
            let mut v4: Rc<UH0> = method223(v3, s_v1);
            let mut v5: Rc<str> = written_of_65(p_v2);
            Rc::new(UH0::UH0_Cons(v5, v4))
        }
        UH7::UH7_Nil => {
            s_v1
        }
    }
}
fn literal_pieces_222(mut text_v0: Rc<str>) -> Rc<UH0> {
    let fill_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let (mut v2, mut v3): (Rc<UH3>, Rc<UH7>) = literal_split_of_192(fill_v1, text_v0);
    let s_v4: Rc<UH7> = { thread_local!{ static CASE: Rc<UH7> = Rc::new(UH7::UH7_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH7> = method103(v3, s_v4);
    let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    method223(v5, s_v6)
}
fn template_221(mut text_v0: Rc<str>) -> bool {
    let fill_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Rc<str> = without_literals_191(fill_v1.clone(), text_v0.clone());
    let old_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("++#"); } LIT.with(|lit| lit.clone()) };
    let backend_v4: Rc<str> = Rc::<str>::from(backend_v2.replace(&*old_v3, &*fill_v1));
    let old_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("^^"); } LIT.with(|lit| lit.clone()) };
    let backend_v6: Rc<str> = Rc::<str>::from(backend_v4.replace(&*old_v5, &*fill_v1));
    let old_v7: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("("); } LIT.with(|lit| lit.clone()) };
    let mut backend_v8: Rc<str> = Rc::<str>::from(backend_v6.replace(&*old_v7, &*fill_v1));
    let old_v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(")"); } LIT.with(|lit| lit.clone()) };
    let bare_v10: Rc<str> = Rc::<str>::from(backend_v8.replace(&*old_v9, &*fill_v1));
    let body_v11: Rc<UH0> = literal_pieces_222(text_v0);
    let mut v12: bool = match Rc::unwrap_or_clone(body_v11) {
        UH0::UH0_Nil => {
            true
        }
        _ => {
            false
        }
    };
    let mut v13: bool = v12 != true;
    if v13 {
        let mut v14: Rc<str> = Rc::<str>::from((bare_v10).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
        let mut v15: bool = &*v14 == "";
        v15
    } else {
        false
    }
}
fn body_weight_83(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut ls_v2: Rc<UH0>) -> i32 {
    let text_v3: Rc<str> = joined_lines_175(ls_v2.clone());
    let mut v4: bool = data_literal_189(nominals_v1.clone(), text_v3.clone());
    let mut v6: bool = if v4 {
        true
    } else {
        structural_212(nominals_v1, ls_v2.clone(), text_v3.clone())
    };
    if v6 {
        0i32
    } else {
        let mut v7: bool = template_221(text_v3.clone());
        if v7 {
            let texts_v8: Rc<UH0> = literal_pieces_222(text_v3);
            heaviest_84(tlds_v0, texts_v8)
        } else {
            shaped_weight_128(tlds_v0, ls_v2, text_v3)
        }
    }
}
fn after_equals_226(mut v0: Rc<UH0>) -> US14 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v2, rest_v3) => {
                let backend_v2: Rc<str> = backend_v2;
                let rest_v3: Rc<UH0> = rest_v3;
                let mut v4: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                let mut v5: bool = &*v4 == "=";
                if v5 {
                    return US14::US14_Body(rest_v3);
                } else {
                    v0 = rest_v3;
                    continue;
                }
            }
            UH0::UH0_Nil => {
                return US14::US14_NoHeader;
            }
        }
    }
}
fn method228(mut v0: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: bool = v1 <= 0i32;
        if v2 {
            return -1i32;
        } else {
            let i_v3: i32 = v1.wrapping_sub(1i32);
            let mut v4: u8 = v0.clone().as_bytes()[i_v3 as usize];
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
                v1 = i_v3;
                continue;
            } else {
                return i_v3;
            }
        }
    }
}
fn equals_line_227(mut backend_v0: Rc<str>) -> bool {
    let len_v1: i32 = (backend_v0.clone().len() as i32);
    let backend_v2: i32 = method228(backend_v0.clone(), len_v1);
    let backend_v3: Rc<str> = string_slice(&backend_v0, 0i32 as i64, backend_v2 as i64);
    let search_v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" ="); } LIT.with(|lit| lit.clone()) };
    let mut v5: bool = backend_v3.ends_with(&*search_v4);
    v5
}
fn inline_at_231(mut backend_v0: Rc<str>) -> i32 {
    let search_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" = "); } LIT.with(|lit| lit.clone()) };
    let backend_v2: Option<usize> = backend_v0.find(&*search_v1);
    let x_v3: Option<usize> = method153(backend_v2);
    let mut v4: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v5: Option<i32> = x_v3.map(|x| v4(x));
    let mut v7: i32 = v5.unwrap_or(-1i32);
    v7
}
fn has_inline_body_230(mut first_v0: Rc<str>) -> bool {
    let at_v1: i32 = inline_at_231(first_v0.clone());
    let backend_v2: i32 = at_v1.wrapping_add(3i32);
    let x_v3: usize = ((backend_v2) as usize);
    let backend_v4: i32 = backend_v2.wrapping_add(1i32);
    let x_v5: usize = ((backend_v4) as usize);
    let next_v6: Rc<str> = Rc::<str>::from(&(first_v0)[x_v3..x_v5]);
    let mut v7: bool = at_v1 >= 0i32;
    let v10: bool = if v7 {
        let mut v8: i32 = (first_v0.len() as i32);
        let mut v9: bool = backend_v2 < v8;
        v9
    } else {
        false
    };
    let mut v12: bool = if v10 {
        let mut v11: bool = &*next_v6 != " ";
        v11
    } else {
        false
    };
    if v12 {
        let mut v13: bool = &*next_v6 != "\t";
        v13
    } else {
        false
    }
}
fn inline_line_229(mut first_v0: Rc<str>) -> bool {
    let mut v1: bool = has_inline_body_230(first_v0.clone());
    if v1 {
        let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v3: bool = first_v0.starts_with(&*v2);
        let mut v4: bool = v3 == false;
        v4
    } else {
        false
    }
}
fn inline_body_232(mut first_v0: Rc<str>) -> Rc<str> {
    let at_v1: i32 = inline_at_231(first_v0.clone());
    let backend_v2: i32 = at_v1.wrapping_add(3i32);
    let mut v3: i32 = (first_v0.clone().len() as i32);
    let mut v4: i32 = v3.wrapping_sub(at_v1);
    let backend_v5: i32 = v4.wrapping_sub(3i32);
    let x_v6: usize = ((backend_v2) as usize);
    let backend_v7: i32 = backend_v2.wrapping_add(backend_v5);
    let x_v8: usize = ((backend_v7) as usize);
    let mut v9: Rc<str> = Rc::<str>::from(&(first_v0)[x_v6..x_v8]);
    v9
}
fn header_of_225(mut s_v0: Rc<str>, mut rest_v1: Rc<UH0>) -> US14 {
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///"); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":#"); } LIT.with(|lit| lit.clone()) };
    let mut v4: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH0> = Rc::new(UH0::UH0_Cons(v3, v4));
    let prefixes_v6: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v5));
    let mut v7: bool = starts_with_any_205(prefixes_v6, s_v0.clone());
    if v7 {
        US14::US14_NoHeader
    } else {
        let mut v9: bool = equals_line_227(s_v0.clone());
        if v9 {
            US14::US14_Body(rest_v1)
        } else {
            let mut v11: bool = inline_line_229(s_v0.clone());
            if v11 {
                let mut v12: Rc<str> = inline_body_232(s_v0);
                let mut v13: Rc<UH0> = Rc::new(UH0::UH0_Cons(v12, rest_v1));
                US14::US14_Body(v13)
            } else {
                after_equals_226(rest_v1)
            }
        }
    }
}
fn split_header_224(mut v0: &Rc<UH0>) -> US14 {
    match &**v0 {
        UH0::UH0_Cons(first_v2, rest_v3) => {
            let first_v2: Rc<str> = first_v2.clone();
            let rest_v3: Rc<UH0> = rest_v3.clone();
            header_of_225(first_v2, rest_v3)
        }
        UH0::UH0_Nil => {
            US14::US14_NoHeader
        }
    }
}
fn header_weight_82(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut lines_v2: &Rc<UH0>, mut text_v3: Rc<str>) -> i32 {
    let mut v4: US14 = split_header_224(lines_v2);
    match v4 {
        US14::US14_Body(body_v5) => {
            let body_v5: Rc<UH0> = body_v5;
            body_weight_83(tlds_v0, nominals_v1, body_v5)
        }
        US14::US14_NoHeader => {
            weight_of_86(tlds_v0, text_v3)
        }
    }
}
fn drop_docs_234(mut v0: Rc<UH0>) -> Rc<UH0> {
    loop {
        match &*v0 {
            UH0::UH0_Cons(backend_v1, lines_v2) => {
                let backend_v1: Rc<str> = backend_v1.clone();
                let lines_v2: Rc<UH0> = lines_v2.clone();
                let search_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///"); } LIT.with(|lit| lit.clone()) };
                let mut v4: bool = backend_v1.starts_with(&*search_v3);
                let mut v8: bool = if v4 {
                    let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///>"); } LIT.with(|lit| lit.clone()) };
                    let mut v6: bool = backend_v1.starts_with(&*search_v5);
                    let mut v7: bool = v6 == false;
                    v7
                } else {
                    false
                };
                if v8 {
                    v0 = lines_v2;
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
fn undocumented_233(mut lines_v0: Rc<UH0>) -> Rc<UH0> {
    let rest_v1: Rc<UH0> = drop_docs_234(lines_v0.clone());
    match &*rest_v1 {
        UH0::UH0_Nil => {
            lines_v0
        }
        _ => {
            rest_v1
        }
    }
}
fn plain_ident_239(mut backend_v0: Rc<str>) -> bool {
    let mut v1: bool = &*backend_v0 != "";
    if v1 {
        let search_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v3: bool = backend_v0.contains(&*search_v2);
        let mut v4: bool = v3 == false;
        let mut v8: bool = if v4 {
            let search_v5: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("("); } LIT.with(|lit| lit.clone()) };
            let mut v6: bool = backend_v0.contains(&*search_v5);
            let mut v7: bool = v6 == false;
            v7
        } else {
            false
        };
        let mut v12: bool = if v8 {
            let search_v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(")"); } LIT.with(|lit| lit.clone()) };
            let v10: bool = backend_v0.contains(&*search_v9);
            let mut v11: bool = v10 == false;
            v11
        } else {
            false
        };
        let v16: bool = if v12 {
            let search_v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\\"); } LIT.with(|lit| lit.clone()) };
            let mut v14: bool = backend_v0.contains(&*search_v13);
            let mut v15: bool = v14 == false;
            v15
        } else {
            false
        };
        if v16 {
            let search_v17: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\""); } LIT.with(|lit| lit.clone()) };
            let v18: bool = backend_v0.contains(&*search_v17);
            let v19: bool = v18 == false;
            v19
        } else {
            false
        }
    } else {
        false
    }
}
fn drop_front_240(mut backend_v0: i32, mut backend_v1: Rc<str>) -> Rc<str> {
    let mut v2: i32 = (backend_v1.clone().len() as i32);
    let backend_v3: i32 = v2.wrapping_sub(backend_v0);
    let x_v4: usize = ((backend_v0) as usize);
    let backend_v5: i32 = backend_v0.wrapping_add(backend_v3);
    let x_v6: usize = ((backend_v5) as usize);
    let mut v7: Rc<str> = Rc::<str>::from(&(backend_v1)[x_v4..x_v6]);
    v7
}
fn export_line_238(mut backend_v0: Rc<str>) -> bool {
    let t_v1: Rc<str> = Rc::<str>::from((backend_v0).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
    let search_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("export \""); } LIT.with(|lit| lit.clone()) };
    let mut v3: bool = t_v1.starts_with(&*search_v2);
    let rest_v7: Rc<str> = if v3 {
        let n_v4: i32 = 8i32;
        drop_front_240(n_v4, t_v1)
    } else {
        let mut v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v6
    };
    let search_v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\" "); } LIT.with(|lit| lit.clone()) };
    let mut backend_v9: Option<usize> = rest_v7.find(&*search_v8);
    let x_v10: Option<usize> = method153(backend_v9);
    let mut v11: Rc<dyn Fn((usize)) -> i32> = closure17();
    let mut v12: Option<i32> = x_v10.map(|x| v11(x));
    let close_v14: i32 = v12.unwrap_or(-1i32);
    let mut v15: bool = close_v14 > 0i32;
    if v15 {
        let n_v16: i32 = close_v14.wrapping_add(2i32);
        let s_v17: Rc<str> = drop_front_240(n_v16, rest_v7);
        plain_ident_239(s_v17)
    } else {
        false
    }
}
fn export_body_237(mut v0: Rc<UH0>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v1, body_v2) => {
                let backend_v1: Rc<str> = backend_v1;
                let body_v2: Rc<UH0> = body_v2;
                let mut v3: bool = match &*body_v2 {
                    UH0::UH0_Nil => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                if v3 {
                    let mut v4: Rc<str> = Rc::<str>::from((backend_v1).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let mut v5: bool = &*v4 == "0i32";
                    return v5;
                } else {
                    let mut v6: bool = export_line_238(backend_v1);
                    if v6 {
                        v0 = body_v2;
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
fn method241(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method241(v3, s_v1);
            let mut v5: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v6: bool = &*v5 != "";
            if v6 {
                Rc::new(UH0::UH0_Cons(backend_v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn export_table_236(mut s_v0: Rc<str>) -> bool {
    let separator_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator_v1, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = method241(v2, s_v3);
    match Rc::unwrap_or_clone(v4) {
        UH0::UH0_Cons(backend_v5, lines_v6) => {
            let backend_v5: Rc<str> = backend_v5;
            let lines_v6: Rc<UH0> = lines_v6;
            let mut v7: Rc<str> = Rc::<str>::from((backend_v5).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v8: bool = &*v7 == ":= main () : i32 =";
            if v8 {
                export_body_237(lines_v6)
            } else {
                false
            }
        }
        UH0::UH0_Nil => {
            false
        }
    }
}
fn host_body_243(mut v0: Rc<UH0>) -> bool {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(backend_v1, body_v2) => {
                let backend_v1: Rc<str> = backend_v1;
                let body_v2: Rc<UH0> = body_v2;
                let mut v3: bool = match &*body_v2 {
                    UH0::UH0_Nil => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                if v3 {
                    let mut v4: Rc<str> = Rc::<str>::from((backend_v1).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let mut v5: bool = &*v4 == "\"\"\"";
                    return v5;
                } else {
                    let search_v6: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("        "); } LIT.with(|lit| lit.clone()) };
                    let mut v7: bool = backend_v1.starts_with(&*search_v6);
                    if v7 {
                        v0 = body_v2;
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
fn method244(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(backend_v2, v3) => {
            let backend_v2: Rc<str> = backend_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method244(v3, s_v1);
            let mut v5: Rc<str> = Rc::<str>::from((backend_v2).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
            let mut v6: bool = &*v5 != "";
            if v6 {
                Rc::new(UH0::UH0_Cons(backend_v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn host_global_242(mut s_v0: Rc<str>) -> bool {
    let separator_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator_v1, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let lines_v4: Rc<UH0> = method244(v2, s_v3);
    match Rc::unwrap_or_clone(lines_v4) {
        UH0::UH0_Cons(_, v6) => {
            let mut v6: Rc<UH0> = v6;
            match Rc::unwrap_or_clone(v6) {
                UH0::UH0_Cons(backend_v7, lines_v8) => {
                    let backend_v7: Rc<str> = backend_v7;
                    let lines_v8: Rc<UH0> = lines_v8;
                    let mut v9: Rc<str> = Rc::<str>::from((backend_v7).trim_matches(|c: char| { let n = c as u32; n == 32 || n == 9 || n == 13 || n == 10 }));
                    let v10: bool = &*v9 == "global \"\"\"";
                    if v10 {
                        host_body_243(lines_v8)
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
fn declared_block_235(mut text_v0: Rc<str>) -> bool {
    let mut v1: bool = host_global_242(text_v0.clone());
    if v1 {
        true
    } else {
        export_table_236(text_v0)
    }
}
fn ruled_weight_81(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut s_v2: Rc<str>) -> i32 {
    let separator_v3: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let lines_v4: Rc<UH0> = split_list_36(separator_v3, s_v2.clone());
    let lines_v5: Rc<UH0> = undocumented_233(lines_v4);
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
    let prefixes_v18: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v17));
    let s_v19: Rc<str> = joined_lines_175(lines_v5.clone());
    let mut v20: bool = starts_with_any_205(prefixes_v18, s_v19);
    let v22: bool = if v20 {
        true
    } else {
        declared_block_235(s_v2.clone())
    };
    if v22 {
        0i32
    } else {
        header_weight_82(tlds_v0, nominals_v1, &lines_v5, s_v2)
    }
}
fn no_tlds_246() -> US4 {
    let mut v0: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    US4::US4_Listed(v0)
}
fn method249(mut v0: &Rc<RefCell<Mut1>>, mut x_v1: Rc<str>) -> () {
    let s_v2: Rc<str> = v0.borrow().l0.clone();
    let mut v3: Rc<str> = string_concat(&[&*s_v2, &*x_v1]);
    v0.borrow_mut().l0 = v3;
    ()
}
fn format_real_248(mut x_v0: i32) -> Rc<str> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
    let result_v2: Rc<RefCell<Mut1>> = Rc::new(RefCell::new(Mut1 { l0: v1 }));
    let s_v3: Rc<str> = Rc::<str>::from(format!("{}", x_v0));
    method249(&result_v2, s_v3);
    let mut v4: Rc<str> = result_v2.borrow().l0.clone();
    v4
}
fn header_text_247(mut x_v0: i32) -> Rc<str> {
    let b_v1: Rc<str> = format_real_248(x_v0);
    let mut v3: Rc<str> = string_concat(&["c", &*b_v1, " 1/1\n"]);
    v3
}
fn cell_limit_245(mut k_v0: i32) -> i32 {
    let tlds_v1: US4 = no_tlds_246();
    let s_v2: Rc<str> = header_text_247(k_v0);
    let mut v3: i32 = text_weight_88(tlds_v1, s_v2);
    let mut v4: i32 = weight_value_87(v3);
    let mut v5: i32 = 280i32.wrapping_sub(v4);
    v5
}
fn ruled_finding_251(mut v0: i32, mut v1: i32, mut v2: i32) -> US5 {
    let mut v3: US7 = US7::US7_OverRuled(v0, v1, v2);
    US5::US5_RuledFinding(v3)
}
fn finding_of_250(mut o_v0: i32, mut o_v1: i32, mut o_v2: i32) -> US5 {
    ruled_finding_251(o_v0, o_v1, o_v2)
}
fn ruled_add_80(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut row_v2: i32, mut block_v3: Rc<str>, mut k_v4: i32, mut v5: Rc<UH4>) -> Rc<UH4> {
    let w_v6: i32 = ruled_weight_81(tlds_v0, nominals_v1, block_v3);
    let limit_v7: i32 = cell_limit_245(k_v4);
    let mut v8: i32 = weight_value_87(w_v6);
    let mut v9: i32 = weight_value_87(limit_v7);
    let v10: bool = v8 > v9;
    if v10 {
        let mut v11: US5 = finding_of_250(row_v2, w_v6, limit_v7);
        Rc::new(UH4::UH4_Cons(v11, v5))
    } else {
        v5
    }
}
fn ruled_from_78(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut v2: Rc<UH5>, mut k_v3: i32, mut acc_v4: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH5::UH5_Cons(b_v7, b_v8, bs_v9) => {
                let b_v7: i32 = b_v7;
                let b_v8: Rc<str> = b_v8;
                let bs_v9: Rc<UH5> = bs_v9;
                let k_v10: i32 = k_v3.wrapping_add(1i32);
                let acc_v11: Rc<UH4> = ruled_add_80(tlds_v0.clone(), nominals_v1.clone(), b_v7, b_v8, k_v3, acc_v4);
                (v2, k_v3, acc_v4) = (bs_v9, k_v10, acc_v11);
                continue;
            }
            UH5::UH5_Nil => {
                let s_v5: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                return method79(acc_v4, s_v5);
            }
        }
    }
}
fn method253(mut v0: Rc<UH5>, mut v1: Rc<UH5>) -> Rc<UH5> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH5::UH5_Cons(v2, v3, v4) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH5> = v4;
                let s_v5: Rc<UH5> = Rc::new(UH5::UH5_Cons(v2, v3, v1));
                (v0, v1) = (v4, s_v5);
                continue;
            }
            UH5::UH5_Nil => {
                return v1;
            }
        }
    }
}
fn base_lines_255(mut a_v0: &Rc<RefCell<Vec<Rc<str>>>>, mut backend_v1: i32, mut v2: Rc<UH0>) -> Rc<UH0> {
    let a_v0_ref = a_v0.borrow();
    loop {
        let mut v3: bool = backend_v1 < 0i32;
        if v3 {
            return v2;
        } else {
            let i_v4: i32 = backend_v1.wrapping_sub(1i32);
            let mut v5: Rc<str> = a_v0_ref[backend_v1 as usize].clone();
            let acc_v6: Rc<UH0> = Rc::new(UH0::UH0_Cons(v5, v2));
            (backend_v1, v2) = (i_v4, acc_v6);
            continue;
        }
    }
}
fn source_lines_254(mut backend_v0: Rc<str>) -> Rc<UH0> {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\r\n"); } LIT.with(|lit| lit.clone()) };
    let separator_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let backend_v3: Rc<str> = Rc::<str>::from(backend_v0.replace(&*v1, &*separator_v2));
    let a_v4: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(backend_v3.split(&*separator_v2).map(|x| Rc::<str>::from(x)).collect::<Vec<Rc<str>>>()));
    let mut v5: i32 = (a_v4.borrow().len() as i32);
    let i_v6: i32 = v5.wrapping_sub(1i32);
    let acc_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    base_lines_255(&a_v4, i_v6, acc_v7)
}
fn blank_seen_258(mut v0: Rc<UH5>, mut v1: Rc<UH0>, mut v2: i32, mut v3: i32, mut v4: bool) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let mut v5: i32 = v3.wrapping_add(1i32);
    (v0, v1, v2, v5, v4)
}
fn method261(mut v0: Rc<str>, mut v1: i32) -> i32 {
    loop {
        let mut v2: bool = v1 <= 0i32;
        if v2 {
            return -1i32;
        } else {
            let i_v3: i32 = v1.wrapping_sub(1i32);
            let mut v4: u8 = v0.clone().as_bytes()[i_v3 as usize];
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
                v1 = i_v3;
                continue;
            } else {
                return i_v3;
            }
        }
    }
}
fn finished_260(mut v0: Rc<UH5>, mut cur_v1: Rc<UH0>, mut v2: i32, mut v3: i32, mut v4: bool) -> Rc<UH5> {
    match &*cur_v1 {
        UH0::UH0_Nil => {
            v0
        }
        _ => {
            let s_v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
            let ls_v6: Rc<UH0> = method37(cur_v1, s_v5);
            let backend_v7: Rc<str> = joined_lines_175(ls_v6);
            let len_v8: i32 = (backend_v7.clone().len() as i32);
            let mut backend_v9: i32 = method261(backend_v7.clone(), len_v8);
            let v10: Rc<str> = string_slice(&backend_v7, 0i32 as i64, backend_v9 as i64);
            Rc::new(UH5::UH5_Cons(v2, v10, v0))
        }
    }
}
fn new_block_259(mut s_v0: Rc<UH5>, mut s_v1: Rc<UH0>, mut s_v2: i32, mut s_v3: i32, mut s_v4: bool, mut v5: i32, mut v6: Rc<str>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let mut v7: Rc<UH5> = finished_260(s_v0, s_v1, s_v2, s_v3, s_v4);
    let mut v8: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v8));
    (v7, v9, v5, 0i32, true)
}
fn blank_lines_263(mut v0: i32, mut v1: Rc<UH0>) -> Rc<UH0> {
    loop {
        let mut v2: bool = v0 <= 0i32;
        if v2 {
            return v1;
        } else {
            let n_v3: i32 = v0.wrapping_sub(1i32);
            let mut v4: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
            let acc_v5: Rc<UH0> = Rc::new(UH0::UH0_Cons(v4, v1));
            (v0, v1) = (n_v3, acc_v5);
            continue;
        }
    }
}
fn grown_262(mut v0: Rc<UH5>, mut acc_v1: Rc<UH0>, mut v2: i32, mut n_v3: i32, mut v4: bool, mut v5: i32, mut v6: Rc<str>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let start_v7: i32 = if v4 {
        v2
    } else {
        v5
    };
    let mut v8: Rc<UH0> = blank_lines_263(n_v3, acc_v1);
    let mut v9: Rc<UH0> = Rc::new(UH0::UH0_Cons(v6, v8));
    (v0, v9, start_v7, 0i32, true)
}
fn opens_block_264(mut v0: &Rc<UH5>, mut v1: &Rc<UH0>, mut v2: i32, mut v3: i32, mut v4: bool, mut backend_v5: Rc<str>) -> bool {
    let mut v6: bool = v3 > 0i32;
    let mut v7: bool = v6 && v4;
    if v7 {
        let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(" "); } LIT.with(|lit| lit.clone()) };
        let mut v9: bool = backend_v5.starts_with(&*v8);
        let mut v12: bool = if v9 {
            true
        } else {
            let v10: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
            let mut v11: bool = backend_v5.starts_with(&*v10);
            v11
        };
        let mut v13: bool = v12 == false;
        v13
    } else {
        false
    }
}
fn scan_line_257(mut s_v0: Rc<UH5>, mut s_v1: Rc<UH0>, mut s_v2: i32, mut s_v3: i32, mut s_v4: bool, mut row_v5: i32, mut line_v6: Rc<str>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    let mut v7: bool = &*line_v6 == "";
    let (mut v29, mut v30, mut v31, mut v32, mut v33): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = if v7 {
        let (mut v8, mut v9, mut v10, mut v11, mut v12): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = blank_seen_258(s_v0, s_v1, s_v2, s_v3, s_v4);
        (v8, v9, v10, v11, v12)
    } else {
        let mut v13: bool = opens_block_264(&s_v0, &s_v1, s_v2, s_v3, s_v4, line_v6.clone());
        let (mut v24, mut v25, mut v26, mut v27, mut v28): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = if v13 {
            let (mut v14, mut v15, mut v16, mut v17, mut v18): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = new_block_259(s_v0, s_v1, s_v2, s_v3, s_v4, row_v5, line_v6);
            (v14, v15, v16, v17, v18)
        } else {
            let (mut v19, mut v20, mut v21, mut v22, mut v23): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = grown_262(s_v0, s_v1, s_v2, s_v3, s_v4, row_v5, line_v6);
            (v19, v20, v21, v22, v23)
        };
        (v24, v25, v26, v27, v28)
    };
    (v29, v30, v31, v32, v33)
}
fn scan_lines_256(mut s_v0: Rc<UH5>, mut s_v1: Rc<UH0>, mut s_v2: i32, mut s_v3: i32, mut s_v4: bool, mut row_v5: i32, mut v6: Rc<UH0>) -> (Rc<UH5>, Rc<UH0>, i32, i32, bool) {
    loop {
        match &*v6 {
            UH0::UH0_Nil => {
                return (s_v0, s_v1, s_v2, s_v3, s_v4);
            }
            _ => {
                match Rc::unwrap_or_clone(v6) {
                    UH0::UH0_Cons(line_v7, lines_v8) => {
                        let line_v7: Rc<str> = line_v7;
                        let lines_v8: Rc<UH0> = lines_v8;
                        let (mut s_v9, mut s_v10, mut s_v11, mut s_v12, mut s_v13): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = scan_line_257(s_v0, s_v1, s_v2, s_v3, s_v4, row_v5, line_v7);
                        let row_v14: i32 = row_v5.wrapping_add(1i32);
                        (s_v0, s_v1, s_v2, s_v3, s_v4, row_v5, v6) = (s_v9, s_v10, s_v11, s_v12, s_v13, row_v14, lines_v8);
                        continue;
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
fn blocks_252(mut source_v0: Rc<str>) -> Rc<UH5> {
    let s_v1: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
    let s_v2: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let s_v3: i32 = 1i32;
    let s_v4: i32 = 0i32;
    let s_v5: bool = false;
    let row_v6: i32 = 1i32;
    let lines_v7: Rc<UH0> = source_lines_254(source_v0);
    let (mut s_v8, mut s_v9, mut s_v10, mut s_v11, mut s_v12): (Rc<UH5>, Rc<UH0>, i32, i32, bool) = scan_lines_256(s_v1, s_v2, s_v3, s_v4, s_v5, row_v6, lines_v7);
    let mut v13: Rc<UH5> = finished_260(s_v8, s_v9, s_v10, s_v11, s_v12);
    let s_v14: Rc<UH5> = { thread_local!{ static CASE: Rc<UH5> = Rc::new(UH5::UH5_Nil); } CASE.with(|case| case.clone()) };
    method253(v13, s_v14)
}
fn ruled_over_77(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut source_v2: Rc<str>) -> Rc<UH4> {
    let bs_v3: Rc<UH5> = blocks_252(source_v2);
    let k_v4: i32 = 1i32;
    let acc_v5: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    ruled_from_78(tlds_v0, nominals_v1, bs_v3, k_v4, acc_v5)
}
fn block_over_268(mut tlds_v0: US4, mut v1: i32, mut s_v2: Rc<str>, mut k_v3: i32) -> (i32, i32, i32) {
    let mut v4: i32 = text_weight_88(tlds_v0, s_v2);
    let mut v5: i32 = cell_limit_245(k_v3);
    (v1, v4, v5)
}
fn budget_finding_269(mut v0: i32, mut v1: i32, mut v2: i32) -> US5 {
    let mut v3: US6 = US6::US6_OverBudget(v0, v1, v2);
    US5::US5_BudgetFinding(v3)
}
fn block_finding_267(mut tlds_v0: US4, mut b_v1: i32, mut b_v2: Rc<str>, mut k_v3: i32, mut v4: Rc<UH4>) -> Rc<UH4> {
    let (mut o_v5, mut o_v6, mut o_v7): (i32, i32, i32) = block_over_268(tlds_v0, b_v1, b_v2, k_v3);
    let mut v8: i32 = weight_value_87(o_v6);
    let mut v9: i32 = weight_value_87(o_v7);
    let v10: bool = v8 > v9;
    if v10 {
        let mut v11: US5 = budget_finding_269(o_v5, o_v6, o_v7);
        Rc::new(UH4::UH4_Cons(v11, v4))
    } else {
        v4
    }
}
fn over_from_266(mut tlds_v0: US4, mut v1: Rc<UH5>, mut k_v2: i32, mut a_v3: Rc<UH4>) -> Rc<UH4> {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH5::UH5_Cons(b_v6, text_v7, bs_v8) => {
                let b_v6: i32 = b_v6;
                let text_v7: Rc<str> = text_v7;
                let bs_v8: Rc<UH5> = bs_v8;
                let k_v9: i32 = k_v2.wrapping_add(1i32);
                let v10: bool = declared_block_235(text_v7.clone());
                let acc_v12: Rc<UH4> = if v10 {
                    a_v3
                } else {
                    block_finding_267(tlds_v0.clone(), b_v6, text_v7, k_v2, a_v3)
                };
                (v1, k_v2, a_v3) = (bs_v8, k_v9, acc_v12);
                continue;
            }
            UH5::UH5_Nil => {
                let s_v4: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
                return method79(a_v3, s_v4);
            }
        }
    }
}
fn over_budget_265(mut tlds_v0: US4, mut source_v1: Rc<str>) -> Rc<UH4> {
    let bs_v2: Rc<UH5> = blocks_252(source_v1);
    let k_v3: i32 = 1i32;
    let acc_v4: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    over_from_266(tlds_v0, bs_v2, k_v3, acc_v4)
}
fn rewrite_finding_272(mut v0: US9, mut v1: i32, mut v2: i32, mut v3: Rc<str>) -> US5 {
    let mut v4: US8 = US8::US8_Rewritten(v0, v1, v2, v3);
    US5::US5_RewriteFinding(v4)
}
fn method271(mut v0: Rc<UH9>, mut s_v1: Rc<UH4>) -> Rc<UH4> {
    match Rc::unwrap_or_clone(v0) {
        UH9::UH9_Cons(r_v2, r_v3, r_v4, r_v5, v6) => {
            let r_v2: US9 = r_v2;
            let r_v3: i32 = r_v3;
            let r_v4: i32 = r_v4;
            let r_v5: Rc<str> = r_v5;
            let mut v6: Rc<UH9> = v6;
            let mut v7: Rc<UH4> = method271(v6, s_v1);
            let mut v8: US5 = rewrite_finding_272(r_v2, r_v3, r_v4, r_v5);
            Rc::new(UH4::UH4_Cons(v8, v7))
        }
        UH9::UH9_Nil => {
            s_v1
        }
    }
}
fn method274(mut v0: Rc<UH9>, mut v1: Rc<UH9>) -> Rc<UH9> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH9::UH9_Cons(v2, v3, v4, v5, v6) => {
                let mut v2: US9 = v2;
                let mut v3: i32 = v3;
                let mut v4: i32 = v4;
                let mut v5: Rc<str> = v5;
                let mut v6: Rc<UH9> = v6;
                let s_v7: Rc<UH9> = Rc::new(UH9::UH9_Cons(v2, v3, v4, v5, v1));
                (v0, v1) = (v6, s_v7);
                continue;
            }
            UH9::UH9_Nil => {
                return v1;
            }
        }
    }
}
fn method280(mut v0: Rc<UH9>, mut s_v1: Rc<UH9>) -> Rc<UH9> {
    match Rc::unwrap_or_clone(v0) {
        UH9::UH9_Cons(v2, v3, v4, v5, v6) => {
            let mut v2: US9 = v2;
            let mut v3: i32 = v3;
            let mut v4: i32 = v4;
            let mut v5: Rc<str> = v5;
            let mut v6: Rc<UH9> = v6;
            let mut v7: Rc<UH9> = method280(v6, s_v1);
            Rc::new(UH9::UH9_Cons(v2, v3, v4, v5, v7))
        }
        UH9::UH9_Nil => {
            s_v1
        }
    }
}
fn merged_279(mut f_v0: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut s_v1: Rc<UH9>, mut s_v2: Rc<UH9>, mut v3: Rc<UH9>) -> Rc<UH9> {
    loop {
        match &*s_v1 {
            UH9::UH9_Cons(v7, v8, v9, v10, a_v11) => {
                let mut v7: US9 = v7.clone();
                let mut v8: i32 = *v8;
                let mut v9: i32 = *v9;
                let v10: Rc<str> = v10.clone();
                let a_v11: Rc<UH9> = a_v11.clone();
                match &*s_v2 {
                    UH9::UH9_Cons(v15, v16, v17, v18, b_v19) => {
                        let mut v15: US9 = v15.clone();
                        let v16: i32 = *v16;
                        let v17: i32 = *v17;
                        let v18: Rc<str> = v18.clone();
                        let b_v19: Rc<UH9> = b_v19.clone();
                        let mut v20: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = f_v0(v15.clone(), v16, v17, v18.clone());
                        let v21: bool = v20(v7.clone(), v8, v9, v10.clone());
                        if v21 {
                            let o_v22: Rc<UH9> = Rc::new(UH9::UH9_Cons(v15, v16, v17, v18, v3));
                            (s_v2, v3) = (b_v19, o_v22);
                            continue;
                        } else {
                            let o_v24: Rc<UH9> = Rc::new(UH9::UH9_Cons(v7, v8, v9, v10, v3));
                            (s_v1, v3) = (a_v11, o_v24);
                            continue;
                        }
                    }
                    UH9::UH9_Nil => {
                        let s_v12: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                        let mut v13: Rc<UH9> = method274(v3, s_v12);
                        return method280(v13, s_v1);
                    }
                }
            }
            UH9::UH9_Nil => {
                let s_v4: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                let mut v5: Rc<UH9> = method274(v3, s_v4);
                return method280(v5, s_v2);
            }
        }
    }
}
fn merged_pairs_278(mut f_v0: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut v1: Rc<UH10>) -> Rc<UH10> {
    match &*v1 {
        UH10::UH10_Cons(a_v2, v3) => {
            let a_v2: Rc<UH9> = a_v2.clone();
            let mut v3: Rc<UH10> = v3.clone();
            match Rc::unwrap_or_clone(v3) {
                UH10::UH10_Cons(b_v4, runs_v5) => {
                    let b_v4: Rc<UH9> = b_v4;
                    let runs_v5: Rc<UH10> = runs_v5;
                    let o_v6: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                    let mut v7: Rc<UH9> = merged_279(f_v0.clone(), a_v2, b_v4, o_v6);
                    let mut v8: Rc<UH10> = merged_pairs_278(f_v0, runs_v5);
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
fn merged_all_277(mut first_v0: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut runs_v1: Rc<UH10>) -> Rc<UH9> {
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
                        let runs_v5: Rc<UH10> = merged_pairs_278(first_v0.clone(), runs_v1);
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
fn method282(mut v0: Rc<UH10>, mut v1: Rc<UH10>) -> Rc<UH10> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH10::UH10_Cons(v2, v3) => {
                let mut v2: Rc<UH9> = v2;
                let mut v3: Rc<UH10> = v3;
                let s_v4: Rc<UH10> = Rc::new(UH10::UH10_Cons(v2, v1));
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH10::UH10_Nil => {
                return v1;
            }
        }
    }
}
fn falling_283(mut first_v0: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut v1: Rc<UH9>, mut v2: Rc<UH9>) -> (Rc<UH9>, Rc<UH9>) {
    loop {
        match &*v1 {
            UH9::UH9_Cons(v3, v4, v5, v6, l_v7) => {
                let mut v3: US9 = v3.clone();
                let mut v4: i32 = *v4;
                let mut v5: i32 = *v5;
                let mut v6: Rc<str> = v6.clone();
                let l_v7: Rc<UH9> = l_v7.clone();
                let v16: bool = match &*v2 {
                    UH9::UH9_Cons(v8, v9, v10, v11, _) => {
                        let mut v8: US9 = v8.clone();
                        let mut v9: i32 = *v9;
                        let v10: i32 = *v10;
                        let mut v11: Rc<str> = v11.clone();
                        let mut v13: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = first_v0(v3.clone(), v4, v5, v6.clone());
                        v13(v8, v9, v10, v11)
                    }
                    UH9::UH9_Nil => {
                        true
                    }
                };
                if v16 {
                    let cur_v17: Rc<UH9> = Rc::new(UH9::UH9_Cons(v3, v4, v5, v6, v2));
                    (v1, v2) = (l_v7, cur_v17);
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
fn rising_284(mut first_v0: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut v1: Rc<UH9>, mut v2: Rc<UH9>) -> (Rc<UH9>, Rc<UH9>) {
    loop {
        match &*v1 {
            UH9::UH9_Cons(v3, v4, v5, v6, l_v7) => {
                let mut v3: US9 = v3.clone();
                let mut v4: i32 = *v4;
                let mut v5: i32 = *v5;
                let mut v6: Rc<str> = v6.clone();
                let l_v7: Rc<UH9> = l_v7.clone();
                let v17: bool = match &*v2 {
                    UH9::UH9_Cons(v8, v9, v10, v11, _) => {
                        let mut v8: US9 = v8.clone();
                        let mut v9: i32 = *v9;
                        let v10: i32 = *v10;
                        let mut v11: Rc<str> = v11.clone();
                        let mut v13: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = first_v0(v3.clone(), v4, v5, v6.clone());
                        let mut v14: bool = v13(v8, v9, v10, v11);
                        let mut v15: bool = v14 == false;
                        v15
                    }
                    UH9::UH9_Nil => {
                        true
                    }
                };
                if v17 {
                    let cur_v18: Rc<UH9> = Rc::new(UH9::UH9_Cons(v3, v4, v5, v6, v2));
                    (v1, v2) = (l_v7, cur_v18);
                    continue;
                } else {
                    let s_v21: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                    let v22: Rc<UH9> = method274(v2, s_v21);
                    return (v22, v1);
                }
            }
            _ => {
                let s_v25: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                let mut v26: Rc<UH9> = method274(v2, s_v25);
                return (v26, v1);
            }
        }
    }
}
fn runs_of_281(mut first_v0: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut l_v1: Rc<UH9>, mut v2: Rc<UH10>) -> Rc<UH10> {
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
                        let mut v15: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> = first_v0(v10, v11, v12, v13);
                        let v16: bool = v15(v5, v6, v7, v8);
                        if v16 {
                            let cur_v17: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                            let (mut v18, mut l_v19): (Rc<UH9>, Rc<UH9>) = falling_283(first_v0.clone(), l_v1, cur_v17);
                            let acc_v20: Rc<UH10> = Rc::new(UH10::UH10_Cons(v18, v2));
                            (l_v1, v2) = (l_v19, acc_v20);
                            continue;
                        } else {
                            let cur_v22: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                            let (mut v23, mut l_v24): (Rc<UH9>, Rc<UH9>) = rising_284(first_v0.clone(), l_v1, cur_v22);
                            let acc_v25: Rc<UH10> = Rc::new(UH10::UH10_Cons(v23, v2));
                            (l_v1, v2) = (l_v24, acc_v25);
                            continue;
                        }
                    }
                    _ => {
                        let cur_v28: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                        let (mut v29, mut l_v30): (Rc<UH9>, Rc<UH9>) = rising_284(first_v0.clone(), l_v1, cur_v28);
                        let acc_v31: Rc<UH10> = Rc::new(UH10::UH10_Cons(v29, v2));
                        (l_v1, v2) = (l_v30, acc_v31);
                        continue;
                    }
                }
            }
            UH9::UH9_Nil => {
                let s_v3: Rc<UH10> = { thread_local!{ static CASE: Rc<UH10> = Rc::new(UH10::UH10_Nil); } CASE.with(|case| case.clone()) };
                return method282(v2, s_v3);
            }
        }
    }
}
fn sorted_by_276(mut first_v0: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>>, mut l_v1: Rc<UH9>) -> Rc<UH9> {
    let acc_v2: Rc<UH10> = { thread_local!{ static CASE: Rc<UH10> = Rc::new(UH10::UH10_Nil); } CASE.with(|case| case.clone()) };
    let runs_v3: Rc<UH10> = runs_of_281(first_v0.clone(), l_v1, acc_v2);
    merged_all_277(first_v0, runs_v3)
}
fn by_column_285(mut v0: US9, mut v1: i32, mut v2: i32, mut v3: &Rc<str>, mut v4: US9, mut v5: i32, mut v6: i32, mut v7: &Rc<str>) -> bool {
    let mut v8: bool = v2 < v6;
    v8
}
fn closure27(mut v0: US9, mut v1: i32, mut v2: i32, mut v3: Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> {
    Rc::new(move |mut v4: US9, mut v5: i32, mut v6: i32, mut v7: Rc<str>| -> bool {
        by_column_285(v0.clone(), v1, v2, &v3, v4, v5, v6, &v7)
    })
}
fn closure26() -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>> = Rc::new(move |mut v0: US9, mut v1: i32, mut v2: i32, mut v3: Rc<str>| -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool> {
        closure27(v0, v1, v2, v3)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn word_point_292(mut c_v0: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c_v0);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c_v0 == 95i32;
        v2
    };
    if v3 {
        true
    } else {
        wide_word_110(c_v0)
    }
}
fn closure28() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        word_point_292(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn letter_point_295(mut c_v0: i32) -> bool {
    let mut v1: bool = ascii_letter_62(c_v0);
    if v1 {
        true
    } else {
        wide_word_110(c_v0)
    }
}
fn method294(mut v0: Rc<UH3>, mut v1: bool) -> bool {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH3::UH3_Cons(c_v2, v3) => {
                let c_v2: i32 = c_v2;
                let mut v3: Rc<UH3> = v3;
                let s_v5: bool = if v1 {
                    true
                } else {
                    letter_point_295(c_v2)
                };
                (v0, v1) = (v3, s_v5);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn has_letter_293(mut v0: Rc<UH3>) -> bool {
    let s_v1: bool = false;
    method294(v0, s_v1)
}
fn hashtag_body_291(mut v0: i32, mut cps_v1: Rc<UH3>) -> US12 {
    let f_v2: Rc<dyn Fn(i32) -> bool> = closure28();
    let acc_v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut r_v4, mut r_v5): (Rc<UH3>, Rc<UH3>) = run_while_58(f_v2, cps_v1, acc_v3);
    let mut v6: bool = has_letter_293(r_v4.clone());
    if v6 {
        let mut v7: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, r_v4));
        US12::US12_Some(v7, r_v5)
    } else {
        US12::US12_None
    }
}
fn hash_sign_296(mut v0: i32) -> bool {
    let mut v1: bool = v0 == 35i32;
    if v1 {
        true
    } else {
        let mut v2: bool = v0 == 65283i32;
        v2
    }
}
fn blocks_hashtag_297(mut c_v0: i32) -> bool {
    let mut v1: bool = word_point_292(c_v0);
    let mut v3: bool = if v1 {
        true
    } else {
        let mut v2: bool = c_v0 == 38i32;
        v2
    };
    if v3 {
        true
    } else {
        hash_sign_296(c_v0)
    }
}
fn hashtag_at_290(mut prev_v0: i32, mut v1: &Rc<UH3>) -> US12 {
    match &**v1 {
        UH3::UH3_Cons(c_v2, rest_v3) => {
            let c_v2: i32 = *c_v2;
            let rest_v3: Rc<UH3> = rest_v3.clone();
            let mut v4: bool = hash_sign_296(c_v2);
            let mut v7: bool = if v4 {
                let mut v5: bool = blocks_hashtag_297(prev_v0);
                let mut v6: bool = v5 == false;
                v6
            } else {
                false
            };
            if v7 {
                hashtag_body_291(c_v2, rest_v3)
            } else {
                US12::US12_None
            }
        }
        UH3::UH3_Nil => {
            US12::US12_None
        }
    }
}
fn handle_point_300(mut c_v0: i32) -> bool {
    let mut v1: bool = ascii_alnum_61(c_v0);
    if v1 {
        true
    } else {
        let mut v2: bool = c_v0 == 95i32;
        v2
    }
}
fn closure29() -> Rc<dyn Fn(i32) -> bool> {
    thread_local!{ static CLOSURE: Rc<dyn Fn(i32) -> bool> = Rc::new(move |mut v0: i32| -> bool {
        handle_point_300(v0)
    }); } CLOSURE.with(|closure| closure.clone())
}
fn at_sign_302(mut v0: i32) -> bool {
    let mut v1: bool = v0 == 64i32;
    if v1 {
        true
    } else {
        let mut v2: bool = v0 == 65312i32;
        v2
    }
}
fn handle_ends_301(mut c_v0: i32) -> bool {
    let mut v1: bool = handle_point_300(c_v0);
    let mut v2: bool = v1 == false;
    if v2 {
        let mut v3: bool = at_sign_302(c_v0);
        let mut v4: bool = v3 == false;
        v4
    } else {
        false
    }
}
fn mention_body_299(mut v0: i32, mut cps_v1: Rc<UH3>) -> US12 {
    let f_v2: Rc<dyn Fn(i32) -> bool> = closure29();
    let acc_v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut r_v4, mut r_v5): (Rc<UH3>, Rc<UH3>) = run_while_58(f_v2, cps_v1, acc_v3);
    let s_v6: i32 = 0i32;
    let n_v7: i32 = method98(r_v4.clone(), s_v6);
    let mut v8: bool = n_v7 >= 1i32;
    let v10: bool = if v8 {
        let mut v9: bool = n_v7 <= 15i32;
        v9
    } else {
        false
    };
    let mut v13: bool = if v10 {
        let next_v11: i32 = first_point_63(&r_v5);
        handle_ends_301(next_v11)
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
fn blocks_mention_303(mut c_v0: i32) -> bool {
    let mut v1: bool = word_point_292(c_v0);
    let mut v3: bool = if v1 {
        true
    } else {
        at_sign_302(c_v0)
    };
    let mut v5: bool = if v3 {
        true
    } else {
        let mut v4: bool = c_v0 == 33i32;
        v4
    };
    let mut v7: bool = if v5 {
        true
    } else {
        let mut v6: bool = c_v0 == 35i32;
        v6
    };
    let mut v9: bool = if v7 {
        true
    } else {
        let mut v8: bool = c_v0 == 36i32;
        v8
    };
    let mut v11: bool = if v9 {
        true
    } else {
        let v10: bool = c_v0 == 37i32;
        v10
    };
    let mut v13: bool = if v11 {
        true
    } else {
        let mut v12: bool = c_v0 == 38i32;
        v12
    };
    if v13 {
        true
    } else {
        let mut v14: bool = c_v0 == 42i32;
        v14
    }
}
fn mention_at_298(mut prev_v0: i32, mut v1: &Rc<UH3>) -> US12 {
    match &**v1 {
        UH3::UH3_Cons(c_v2, rest_v3) => {
            let c_v2: i32 = *c_v2;
            let rest_v3: Rc<UH3> = rest_v3.clone();
            let mut v4: bool = at_sign_302(c_v2);
            let mut v7: bool = if v4 {
                let mut v5: bool = blocks_mention_303(prev_v0);
                let mut v6: bool = v5 == false;
                v6
            } else {
                false
            };
            if v7 {
                mention_body_299(c_v2, rest_v3)
            } else {
                US12::US12_None
            }
        }
        UH3::UH3_Nil => {
            US12::US12_None
        }
    }
}
fn suffix_fits_308(mut v0: i32, mut v1: Rc<UH3>, mut p_v2: &Rc<UH3>) -> bool {
    let s_v3: i32 = 0i32;
    let m_v4: i32 = method98(v1, s_v3);
    let mut v5: bool = v0 == 46i32;
    let mut v7: bool = if v5 {
        true
    } else {
        let mut v6: bool = v0 == 95i32;
        v6
    };
    let mut v9: bool = if v7 {
        let mut v8: bool = m_v4 >= 1i32;
        v8
    } else {
        false
    };
    let mut v11: bool = if v9 {
        let v10: bool = m_v4 <= 2i32;
        v10
    } else {
        false
    };
    if v11 {
        let c_v12: i32 = first_point_63(p_v2);
        let mut v13: bool = word_point_292(c_v12);
        let mut v14: bool = v13 == false;
        v14
    } else {
        false
    }
}
fn cashtag_suffix_307(mut v0: Rc<UH3>, mut d_v1: i32, mut cps_v2: Rc<UH3>, mut v3: Rc<UH3>) -> US12 {
    let f_v4: Rc<dyn Fn(i32) -> bool> = closure14();
    let acc_v5: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut g_v6, mut g_v7): (Rc<UH3>, Rc<UH3>) = run_while_58(f_v4, cps_v2, acc_v5);
    let mut v8: bool = suffix_fits_308(d_v1, g_v6.clone(), &g_v7);
    if v8 {
        let mut s_v9: Rc<UH3> = Rc::new(UH3::UH3_Cons(d_v1, g_v6));
        let v10: Rc<UH3> = method198(v0, s_v9);
        US12::US12_Some(v10, g_v7)
    } else {
        let mut v12: bool = word_point_292(d_v1);
        if v12 {
            US12::US12_None
        } else {
            US12::US12_Some(v0, v3)
        }
    }
}
fn cashtag_end_306(mut head_v0: Rc<UH3>, mut after_v1: Rc<UH3>) -> US12 {
    match &*after_v1 {
        UH3::UH3_Cons(d_v4, more_v5) => {
            let d_v4: i32 = *d_v4;
            let more_v5: Rc<UH3> = more_v5.clone();
            cashtag_suffix_307(head_v0, d_v4, more_v5, after_v1)
        }
        UH3::UH3_Nil => {
            let mut v2: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
            US12::US12_Some(head_v0, v2)
        }
    }
}
fn cashtag_body_305(mut v0: i32, mut cps_v1: Rc<UH3>) -> US12 {
    let f_v2: Rc<dyn Fn(i32) -> bool> = closure14();
    let acc_v3: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let (mut r_v4, mut r_v5): (Rc<UH3>, Rc<UH3>) = run_while_58(f_v2, cps_v1, acc_v3);
    let s_v6: i32 = 0i32;
    let n_v7: i32 = method98(r_v4.clone(), s_v6);
    let mut v8: bool = n_v7 >= 1i32;
    let v10: bool = if v8 {
        let mut v9: bool = n_v7 <= 6i32;
        v9
    } else {
        false
    };
    if v10 {
        let head_v11: Rc<UH3> = Rc::new(UH3::UH3_Cons(v0, r_v4));
        cashtag_end_306(head_v11, r_v5)
    } else {
        US12::US12_None
    }
}
fn blocks_cashtag_309(mut c_v0: i32) -> bool {
    let mut v1: bool = word_point_292(c_v0);
    if v1 {
        true
    } else {
        let mut v2: bool = c_v0 == 36i32;
        v2
    }
}
fn cashtag_at_304(mut prev_v0: i32, mut v1: &Rc<UH3>) -> US12 {
    match &**v1 {
        UH3::UH3_Cons(s_v2, rest_v3) => {
            let s_v2: i32 = *s_v2;
            let rest_v3: Rc<UH3> = rest_v3.clone();
            let mut v4: bool = s_v2 == 36i32;
            let mut v7: bool = if v4 {
                let mut v5: bool = blocks_cashtag_309(prev_v0);
                let mut v6: bool = v5 == false;
                v6
            } else {
                false
            };
            if v7 {
                cashtag_body_305(s_v2, rest_v3)
            } else {
                US12::US12_None
            }
        }
        UH3::UH3_Nil => {
            US12::US12_None
        }
    }
}
fn first_mark_289(mut prev_v0: i32, mut cps_v1: &Rc<UH3>) -> US15 {
    let mut v2: US12 = hashtag_at_290(prev_v0, cps_v1);
    let mut v3: US12 = mention_at_298(prev_v0, cps_v1);
    let mut v4: US12 = cashtag_at_304(prev_v0, cps_v1);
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
fn marked_310(mut v0: i32, mut v1: i32, mut v2: US9, mut p_v3: Rc<UH3>) -> (US9, i32, i32, Rc<str>) {
    let mut v4: i32 = v1.wrapping_add(1i32);
    let mut v5: Rc<str> = written_of_65(p_v3);
    (v2, v0, v4, v5)
}
fn mark_step_288(mut row_v0: i32, mut prev_v1: i32, mut at_v2: i32, mut d_v3: i32, mut v4: Rc<UH3>, mut cps_v5: &Rc<UH3>, mut v6: Rc<UH9>) -> (i32, i32, Rc<UH3>, Rc<UH9>) {
    let mut v7: US15 = first_mark_289(prev_v1, cps_v5);
    match v7 {
        US15::US15_None => {
            let mut v20: i32 = at_v2.wrapping_add(1i32);
            (d_v3, v20, v4, v6)
        }
        US15::US15_Some(m_v8, p_v9, v10) => {
            let m_v8: US9 = m_v8;
            let p_v9: Rc<UH3> = p_v9;
            let v10: Rc<UH3> = v10;
            let mut v11: i32 = last_point_113(p_v9.clone(), d_v3);
            let s_v12: i32 = 0i32;
            let mut v13: i32 = method98(p_v9.clone(), s_v12);
            let mut v14: i32 = at_v2.wrapping_add(v13);
            let (mut v15, mut v16, mut v17, mut v18): (US9, i32, i32, Rc<str>) = marked_310(row_v0, at_v2, m_v8, p_v9);
            let v19: Rc<UH9> = Rc::new(UH9::UH9_Cons(v15, v16, v17, v18, v6));
            (v11, v14, v10, v19)
        }
    }
}
fn scan_marks_287(mut row_v0: i32, mut prev_v1: i32, mut at_v2: i32, mut cps_v3: Rc<UH3>, mut acc_v4: Rc<UH9>) -> Rc<UH9> {
    loop {
        match &*cps_v3 {
            UH3::UH3_Cons(c_v5, rest_v6) => {
                let c_v5: i32 = *c_v5;
                let rest_v6: Rc<UH3> = rest_v6.clone();
                let (mut prev_v7, mut at_v8, mut cps_v9, mut acc_v10): (i32, i32, Rc<UH3>, Rc<UH9>) = mark_step_288(row_v0, prev_v1, at_v2, c_v5, rest_v6, &cps_v3, acc_v4);
                (prev_v1, at_v2, cps_v3, acc_v4) = (prev_v7, at_v8, cps_v9, acc_v10);
                continue;
            }
            UH3::UH3_Nil => {
                return acc_v4;
            }
        }
    }
}
fn marks_of_286(mut row_v0: i32, mut cps_v1: Rc<UH3>) -> Rc<UH9> {
    let prev_v2: i32 = -1i32;
    let at_v3: i32 = 0i32;
    let acc_v4: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH9> = scan_marks_287(row_v0, prev_v2, at_v3, cps_v1, acc_v4);
    let s_v6: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    method274(v5, s_v6)
}
fn link_rewrite_313(mut v0: i32, mut v1: Rc<str>, mut v2: i32) -> (US9, i32, i32, Rc<str>) {
    let mut v3: i32 = v2.wrapping_add(1i32);
    let mut v4: US9 = US9::US9_Autolink;
    (v4, v0, v3, v1)
}
fn method312(mut v0: i32, mut v1: Rc<UH6>, mut s_v2: Rc<UH9>) -> Rc<UH9> {
    match Rc::unwrap_or_clone(v1) {
        UH6::UH6_Cons(v3, v4, v5) => {
            let mut v3: i32 = v3;
            let mut v4: Rc<str> = v4;
            let mut v5: Rc<UH6> = v5;
            let mut v6: Rc<UH9> = method312(v0, v5, s_v2);
            let (mut v7, mut v8, mut v9, mut v10): (US9, i32, i32, Rc<str>) = link_rewrite_313(v0, v4, v3);
            Rc::new(UH9::UH9_Cons(v7, v8, v9, v10, v6))
        }
        UH6::UH6_Nil => {
            s_v2
        }
    }
}
fn method314(mut v0: Rc<UH6>, mut v1: Rc<UH6>) -> Rc<UH6> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH6::UH6_Cons(v2, v3, v4) => {
                let mut v2: i32 = v2;
                let mut v3: Rc<str> = v3;
                let mut v4: Rc<UH6> = v4;
                let s_v5: Rc<UH6> = Rc::new(UH6::UH6_Cons(v2, v3, v1));
                (v0, v1) = (v4, s_v5);
                continue;
            }
            UH6::UH6_Nil => {
                return v1;
            }
        }
    }
}
fn links_of_311(mut tlds_v0: US4, mut row_v1: i32, mut cps_v2: Rc<UH3>) -> Rc<UH9> {
    let (mut v3, mut v4, mut v5): (i32, i32, Rc<UH6>) = links_in_89(tlds_v0, cps_v2);
    let s_v6: Rc<UH6> = { thread_local!{ static CASE: Rc<UH6> = Rc::new(UH6::UH6_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH6> = method314(v5, s_v6);
    let s_v8: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    method312(row_v1, v7, s_v8)
}
fn line_rewrites_275(mut tlds_v0: US4, mut row_v1: i32, mut backend_v2: Rc<str>) -> Rc<UH9> {
    let backend_v3: Rc<Vec<char>> = Rc::new((&*backend_v2).chars().collect());
    let backend_v4: Rc<Vec<char>> = Rc::new((backend_v3).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v5: usize = (backend_v4).len();
    let x_v6: i32 = ((backend_v5) as i32);
    let i_v7: i32 = 0i32;
    let acc_v8: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let cps_v9: Rc<UH3> = method56(backend_v4, x_v6, i_v7, acc_v8);
    let first_v10: Rc<dyn Fn(US9, i32, i32, Rc<str>) -> Rc<dyn Fn(US9, i32, i32, Rc<str>) -> bool>> = closure26();
    let mut v11: Rc<UH9> = marks_of_286(row_v1, cps_v9.clone());
    let s_v12: Rc<UH9> = links_of_311(tlds_v0, row_v1, cps_v9);
    let l_v13: Rc<UH9> = method280(v11, s_v12);
    sorted_by_276(first_v10, l_v13)
}
fn rewrites_from_273(mut tlds_v0: US4, mut row_v1: i32, mut v2: Rc<UH0>, mut s_v3: Rc<UH9>) -> Rc<UH9> {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH0::UH0_Cons(line_v6, lines_v7) => {
                let line_v6: Rc<str> = line_v6;
                let lines_v7: Rc<UH0> = lines_v7;
                let row_v8: i32 = row_v1.wrapping_add(1i32);
                let mut v9: Rc<UH9> = line_rewrites_275(tlds_v0.clone(), row_v1, line_v6);
                let s_v10: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                let mut v11: Rc<UH9> = method274(v9, s_v10);
                let acc_v12: Rc<UH9> = method280(v11, s_v3);
                (row_v1, v2, s_v3) = (row_v8, lines_v7, acc_v12);
                continue;
            }
            UH0::UH0_Nil => {
                let s_v4: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
                return method274(s_v3, s_v4);
            }
        }
    }
}
fn rewrites_270(mut tlds_v0: US4, mut source_v1: Rc<str>) -> Rc<UH4> {
    let row_v2: i32 = 1i32;
    let lines_v3: Rc<UH0> = source_lines_254(source_v1);
    let acc_v4: Rc<UH9> = { thread_local!{ static CASE: Rc<UH9> = Rc::new(UH9::UH9_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH9> = rewrites_from_273(tlds_v0, row_v2, lines_v3, acc_v4);
    let s_v6: Rc<UH4> = { thread_local!{ static CASE: Rc<UH4> = Rc::new(UH4::UH4_Nil); } CASE.with(|case| case.clone()) };
    method271(v5, s_v6)
}
fn file_findings_75(mut tlds_v0: US4, mut v1: bool, mut nominals_v2: Rc<UH0>, mut source_v3: Rc<str>) -> Rc<UH4> {
    let over_v6: Rc<UH4> = if v1 {
        ruled_over_77(tlds_v0.clone(), nominals_v2, source_v3.clone())
    } else {
        over_budget_265(tlds_v0.clone(), source_v3.clone())
    };
    let mut v7: Rc<UH4> = rewrites_270(tlds_v0, source_v3);
    method76(v7, over_v6)
}
fn mark_name_317(mut body_v0: US9) -> Rc<str> {
    ;
    ;
    ;
    ;
    let mut v1: bool = match &body_v0 {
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
            let mut v8: bool = match &body_v0 {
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
                    let mut v15: bool = match &body_v0 {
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
                            let v22: bool = match body_v0 {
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
    let backend_v41: Rc<str> = match v37 {
        US0::US0_None => {
            std::panic::panic_any::<std::string::String>(format!("{}", { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("Option does not have a value."); } LIT.with(|lit| lit.clone()) }))
        }
        US0::US0_Some(x_v38) => {
            let x_v38: Rc<str> = x_v38;
            x_v38
        }
    };
    let v42: Rc<str> = Rc::<str>::from(backend_v41.to_lowercase());
    v42
}
fn finding_kind_316(mut v0: US5) -> Rc<str> {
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
                    mark_name_317(r_v2)
                }
            }
        }
        US5::US5_RuledFinding(_) => {
            let mut v11: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("over_budget"); } LIT.with(|lit| lit.clone()) };
            v11
        }
    }
}
fn located_320(mut a_v0: Rc<str>, mut x_v1: i32, mut x_v2: i32) -> Rc<str> {
    let b_v4: Rc<str> = format_real_248(x_v1);
    let b_v7: Rc<str> = format_real_248(x_v2);
    let mut v8: Rc<str> = string_concat(&[&*a_v0, ":", &*b_v4, ":", &*b_v7]);
    v8
}
fn over_line_319(mut path_v0: Rc<str>, mut line_v1: i32, mut v2: i32, mut v3: i32, mut b_v4: Rc<str>) -> Rc<str> {
    let x_v5: i32 = weight_value_87(v2);
    let b_v6: Rc<str> = format_real_248(x_v5);
    let x_v9: i32 = weight_value_87(v3);
    let b_v10: Rc<str> = format_real_248(x_v9);
    let column_v12: i32 = 1i32;
    let a_v13: Rc<str> = located_320(path_v0, line_v1, column_v12);
    let v18: Rc<str> = string_concat(&[&*a_v13, ": over_budget: weight ", &*b_v6, " > ", &*b_v10, " (", &*b_v4, ")"]);
    v18
}
fn autolink_hint_323() -> Rc<str> {
    let x_v0: i32 = link_weight_127();
    let b_v1: Rc<str> = format_real_248(x_v0);
    let mut v3: Rc<str> = string_concat(&["a renderer shortens what looks like a domain to a ", &*b_v1, "-character link"]);
    v3
}
fn mark_hint_322(mut v0: US9) -> Rc<str> {
    match v0 {
        US9::US9_Autolink => {
            autolink_hint_323()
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
fn rewrite_line_321(mut path_v0: Rc<str>, mut m_v1: US9, mut line_v2: i32, mut column_v3: i32, mut b_v4: Rc<str>) -> Rc<str> {
    let a_v5: Rc<str> = located_320(path_v0, line_v2, column_v3);
    let b_v7: Rc<str> = mark_name_317(m_v1.clone());
    let b_v12: Rc<str> = mark_hint_322(m_v1);
    let mut v14: Rc<str> = string_concat(&[&*a_v5, ": ", &*b_v7, ": ", &*b_v4, " (", &*b_v12, ")"]);
    v14
}
fn budget_hint_324() -> Rc<str> {
    let x_v0: i32 = link_weight_127();
    let b_v1: Rc<str> = format_real_248(x_v0);
    let mut v3: Rc<str> = string_concat(&["a cell holds 280 weighted characters (CJK and emoji weigh 2, links ", &*b_v1, "), less the cell header; split this definition (check bar: granular excess <= baseline)"]);
    v3
}
fn ruled_hint_325() -> Rc<str> {
    let mut v0: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("measured with the GRANULAR rules (a one-line-arm match counts its longest arm, the header is excluded, a literal-only template counts its heaviest piece, type declarations and pure literals weigh 0, declared :! nominals count as constructors); split this body (check bar: granular excess <= baseline)"); } LIT.with(|lit| lit.clone()) };
    v0
}
fn finding_line_318(mut path_v0: Rc<str>, mut v1: US5) -> Rc<str> {
    match v1 {
        US5::US5_BudgetFinding(v9) => {
            let mut v9: US6 = v9;
            match v9 {
                US6::US6_OverBudget(o_v10, o_v11, o_v12) => {
                    let o_v10: i32 = o_v10;
                    let o_v11: i32 = o_v11;
                    let o_v12: i32 = o_v12;
                    let hint_v13: Rc<str> = budget_hint_324();
                    over_line_319(path_v0, o_v10, o_v11, o_v12, hint_v13)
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
                    rewrite_line_321(path_v0, r_v3, r_v4, r_v5, r_v6)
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
                    let hint_v20: Rc<str> = ruled_hint_325();
                    over_line_319(path_v0, o_v17, o_v18, o_v19, hint_v20)
                }
            }
        }
    }
}
fn method315(mut path_v0: Rc<str>, mut v1: Rc<UH4>, mut s_v2: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v1) {
        UH4::UH4_Cons(f_v3, v4) => {
            let f_v3: US5 = f_v3;
            let mut v4: Rc<UH4> = v4;
            let mut v5: Rc<UH0> = method315(path_v0.clone(), v4, s_v2);
            let a_v6: Rc<str> = finding_kind_316(f_v3.clone());
            let b_v8: Rc<str> = finding_line_318(path_v0, f_v3);
            let mut v9: Rc<str> = string_concat(&[&*a_v6, "\t", &*b_v8]);
            Rc::new(UH0::UH0_Cons(v9, v5))
        }
        UH4::UH4_Nil => {
            s_v2
        }
    }
}
fn findings_rows_73(mut tlds_v0: US4, mut granular_v1: bool, mut text_v2: Rc<str>, mut v3: Rc<str>, mut source_v4: Rc<str>) -> Rc<str> {
    let nominals_v5: Rc<UH0> = wire_list_74(text_v2);
    let mut v6: Rc<UH4> = file_findings_75(tlds_v0, granular_v1, nominals_v5, source_v4);
    let s_v7: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut backend_v8: Rc<UH0> = method315(v3, v6, s_v7);
    let acc_v9: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v10: i32 = 0i32;
    let mut v11: i32 = method26(acc_v9.clone(), backend_v8, s_v10);
    let backend_v12: Rc<Vec<Rc<str>>> = Rc::new(acc_v9.borrow().clone());
    let items_v13: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v12).as_ref().clone()));
    let mut v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v15: Rc<str> = Rc::<str>::from((*items_v13.borrow()).join(&*v14));
    v15
}
fn findings_wire_72(mut granular_v0: bool, mut nominals_v1: Rc<str>, mut path_v2: Rc<str>, mut source_v3: Rc<str>) -> Rc<str> {
    let tlds_v4: US4 = US4::US4_Iana;
    findings_rows_73(tlds_v4, granular_v0, nominals_v1, path_v2, source_v3)
}
fn file_rows_41(mut granular_v0: bool, mut backend_v1: Rc<str>) -> Rc<UH2> {
    let mut v3: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v1);
    let mut v5: Vec<u8> = v3.unwrap();
    let bytes_v6: Vec<u8> = method44(v5);
    let mut v8: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes_v6);
    let backend_v10: std::string::String = v8.unwrap();
    let source_v12: Rc<str> = Rc::<str>::from(String::as_str(&backend_v10));
    let nominals_v15: Rc<str> = if granular_v0 {
        nominals_of_45(backend_v1.clone(), source_v12.clone())
    } else {
        let mut v14: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v14
    };
    let text_v16: Rc<str> = findings_wire_72(granular_v0, nominals_v15, backend_v1, source_v12);
    let v17: Rc<UH0> = lines_of_47(text_v16);
    let s_v18: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
    method42(v17, s_v18)
}
fn method39(mut v0: bool, mut v1: Rc<UH0>, mut s_v2: Rc<UH2>) -> Rc<UH2> {
    match Rc::unwrap_or_clone(v1) {
        UH0::UH0_Cons(path_v3, v4) => {
            let path_v3: Rc<str> = path_v3;
            let mut v4: Rc<UH0> = v4;
            let s_v5: Rc<UH2> = method39(v0, v4, s_v2);
            let mut v6: Rc<UH2> = file_rows_41(v0, path_v3);
            method40(v6, s_v5)
        }
        UH0::UH0_Nil => {
            s_v2
        }
    }
}
fn method326(mut v0: Rc<UH2>) -> () {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(_, backend_v2, v3) => {
                let backend_v2: Rc<str> = backend_v2;
                let mut v3: Rc<UH2> = v3;
                println!("{}", backend_v2);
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
fn method327(mut v0: Rc<UH0>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH0::UH0_Cons(_, v3) => {
                let mut v3: Rc<UH0> = v3;
                let s_v4: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v3, s_v4);
                continue;
            }
            UH0::UH0_Nil => {
                return v1;
            }
        }
    }
}
fn kinds_330() -> Rc<UH0> {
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
fn method333(mut v0: Rc<str>, mut v1: Rc<UH2>, mut v2: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v1) {
            UH2::UH2_Cons(v3, _, v5) => {
                let mut v3: Rc<str> = v3;
                let mut v5: Rc<UH2> = v5;
                let mut v6: bool = &*v3 == &*v0;
                let s_v8: i32 = if v6 {
                    let mut v7: i32 = v2.wrapping_add(1i32);
                    v7
                } else {
                    v2
                };
                (v1, v2) = (v5, s_v8);
                continue;
            }
            UH2::UH2_Nil => {
                return v2;
            }
        }
    }
}
fn count_of_332(mut v0: Rc<str>, mut v1: Rc<UH2>) -> i32 {
    let s_v2: i32 = 0i32;
    method333(v0, v1, s_v2)
}
fn method331(mut rows_v0: Rc<UH2>, mut v1: Rc<UH0>, mut s_v2: Rc<UH11>) -> Rc<UH11> {
    match Rc::unwrap_or_clone(v1) {
        UH0::UH0_Cons(kind_v3, v4) => {
            let kind_v3: Rc<str> = kind_v3;
            let mut v4: Rc<UH0> = v4;
            let mut v5: Rc<UH11> = method331(rows_v0.clone(), v4, s_v2);
            let mut v6: i32 = count_of_332(kind_v3.clone(), rows_v0);
            Rc::new(UH11::UH11_Cons(kind_v3, v6, v5))
        }
        UH0::UH0_Nil => {
            s_v2
        }
    }
}
fn method334(mut v0: Rc<UH11>, mut s_v1: Rc<UH11>) -> Rc<UH11> {
    match Rc::unwrap_or_clone(v0) {
        UH11::UH11_Cons(v2, v3, v4) => {
            let mut v2: Rc<str> = v2;
            let mut v3: i32 = v3;
            let mut v4: Rc<UH11> = v4;
            let mut v5: Rc<UH11> = method334(v4, s_v1);
            let mut v6: bool = v3 > 0i32;
            if v6 {
                Rc::new(UH11::UH11_Cons(v2, v3, v5))
            } else {
                v5
            }
        }
        UH11::UH11_Nil => {
            s_v1
        }
    }
}
fn method335(mut v0: Rc<UH11>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH11::UH11_Cons(a_v2, x_v3, v4) => {
            let a_v2: Rc<str> = a_v2;
            let x_v3: i32 = x_v3;
            let mut v4: Rc<UH11> = v4;
            let mut v5: Rc<UH0> = method335(v4, s_v1);
            let b_v7: Rc<str> = format_real_248(x_v3);
            let mut v8: Rc<str> = string_concat(&[&*a_v2, " ", &*b_v7]);
            Rc::new(UH0::UH0_Cons(v8, v5))
        }
        UH11::UH11_Nil => {
            s_v1
        }
    }
}
fn by_kind_329(mut v0: Rc<UH2>) -> Rc<str> {
    let mut v1: Rc<UH0> = kinds_330();
    let s_v2: Rc<UH11> = { thread_local!{ static CASE: Rc<UH11> = Rc::new(UH11::UH11_Nil); } CASE.with(|case| case.clone()) };
    let mut v3: Rc<UH11> = method331(v0, v1, s_v2);
    let s_v4: Rc<UH11> = { thread_local!{ static CASE: Rc<UH11> = Rc::new(UH11::UH11_Nil); } CASE.with(|case| case.clone()) };
    let mut v5: Rc<UH11> = method334(v3, s_v4);
    let s_v6: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let backend_v7: Rc<UH0> = method335(v5, s_v6);
    let acc_v8: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let mut s_v9: i32 = 0i32;
    let v10: i32 = method26(acc_v8.clone(), backend_v7, s_v9);
    let backend_v11: Rc<Vec<Rc<str>>> = Rc::new(acc_v8.borrow().clone());
    let items_v12: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v11).as_ref().clone()));
    let mut v13: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(", "); } LIT.with(|lit| lit.clone()) };
    let mut v14: Rc<str> = Rc::<str>::from((*items_v12.borrow()).join(&*v13));
    v14
}
fn method336(mut v0: Rc<UH2>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH2::UH2_Cons(_, _, v4) => {
                let mut v4: Rc<UH2> = v4;
                let s_v5: i32 = v1.wrapping_add(1i32);
                (v0, v1) = (v4, s_v5);
                continue;
            }
            UH2::UH2_Nil => {
                return v1;
            }
        }
    }
}
fn report_line_328(mut rows_v0: Rc<UH2>, mut x_v1: i32) -> Rc<str> {
    let kinds_v2: Rc<str> = by_kind_329(rows_v0.clone());
    let s_v3: i32 = 0i32;
    let found_v4: i32 = method336(rows_v0, s_v3);
    let b_v5: Rc<str> = format_real_248(found_v4);
    let b_v8: Rc<str> = format_real_248(x_v1);
    let a_v10: Rc<str> = string_concat(&["cell-budget report: ", &*b_v5, " finding(s) in ", &*b_v8, " file(s)"]);
    let mut v11: bool = &*kinds_v2 == "";
    let b_v15: Rc<str> = if v11 {
        let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(""); } LIT.with(|lit| lit.clone()) };
        v12
    } else {
        let mut v14: Rc<str> = string_concat(&[" (", &*kinds_v2, ")"]);
        v14
    };
    let v16: Rc<str> = string_concat(&[&*a_v10, &*b_v15]);
    v16
}
fn method341(mut v0: Rc<UH12>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH12::UH12_Cons(body_v2, _, v4, v5) => {
                let body_v2: US16 = body_v2;
                let mut v4: i32 = v4;
                let mut v5: Rc<UH12> = v5;
                let mut v6: bool = match body_v2 {
                    US16::US16_CodeKind => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let s_v8: i32 = if v6 {
                    let mut v7: i32 = v1.wrapping_add(v4);
                    v7
                } else {
                    v1
                };
                (v0, v1) = (v5, s_v8);
                continue;
            }
            UH12::UH12_Nil => {
                return v1;
            }
        }
    }
}
fn code_excess_340(mut v0: Rc<UH12>) -> i32 {
    let s_v1: i32 = 0i32;
    method341(v0, s_v1)
}
fn method343(mut body_v0: US16, mut v1: Rc<UH12>, mut v2: i32) -> i32 {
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
                let mut s_v9: i32 = if v7 {
                    let mut v8: i32 = v2.wrapping_add(1i32);
                    v8
                } else {
                    v2
                };
                (v1, v2) = (v6, s_v9);
                continue;
            }
            UH12::UH12_Nil => {
                return v2;
            }
        }
    }
}
fn count_kind_342(mut v0: Rc<UH12>, mut v1: US16) -> i32 {
    let s_v2: i32 = 0i32;
    method343(v1, v0, s_v2)
}
fn method345(mut v0: Rc<UH12>, mut v1: i32) -> i32 {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH12::UH12_Cons(body_v2, v3, _, v5) => {
                let body_v2: US16 = body_v2;
                let mut v3: bool = v3;
                let mut v5: Rc<UH12> = v5;
                let mut v6: bool = match body_v2 {
                    US16::US16_CodeKind => {
                        true
                    }
                    _ => {
                        false
                    }
                };
                let mut v7: bool = v6 && v3;
                let mut s_v9: i32 = if v7 {
                    let mut v8: i32 = v1.wrapping_add(1i32);
                    v8
                } else {
                    v1
                };
                (v0, v1) = (v5, s_v9);
                continue;
            }
            UH12::UH12_Nil => {
                return v1;
            }
        }
    }
}
fn count_over_code_344(mut v0: Rc<UH12>) -> i32 {
    let s_v1: i32 = 0i32;
    method345(v0, s_v1)
}
fn tenths_text_347(mut v0: i32, mut v1: i32) -> Rc<str> {
    let mut v2: bool = v1 < 1i32;
    let c_v3: i32 = if v2 {
        1i32
    } else {
        v1
    };
    let mut v4: i32 = v0.wrapping_mul(2000i32);
    let mut v5: i32 = v4.wrapping_add(c_v3);
    let mut v6: i32 = 2i32.wrapping_mul(c_v3);
    let tenths_v7: i32 = v5.wrapping_div(v6);
    let x_v8: i32 = tenths_v7.wrapping_div(10i32);
    let a_v9: Rc<str> = format_real_248(x_v8);
    let x_v11: i32 = tenths_v7.wrapping_rem(10i32);
    let b_v12: Rc<str> = format_real_248(x_v11);
    let mut v13: Rc<str> = string_concat(&[&*a_v9, ".", &*b_v12]);
    v13
}
fn code_text_346(mut x_v0: i32, mut x_v1: i32) -> Rc<str> {
    let b_v2: Rc<str> = format_real_248(x_v0);
    let b_v5: Rc<str> = format_real_248(x_v1);
    let b_v8: Rc<str> = tenths_text_347(x_v1, x_v0);
    let v10: Rc<str> = string_concat(&["cell-budget granular: code ", &*b_v2, " (over ", &*b_v5, ", ", &*b_v8, "%), "]);
    v10
}
fn data_kinds_text_348(mut rows_v0: Rc<UH12>) -> Rc<str> {
    let k_v1: US16 = US16::US16_DataKind;
    let x_v2: i32 = count_kind_342(rows_v0.clone(), k_v1);
    let b_v3: Rc<str> = format_real_248(x_v2);
    let k_v6: US16 = US16::US16_TemplateKind;
    let x_v7: i32 = count_kind_342(rows_v0, k_v6);
    let b_v8: Rc<str> = format_real_248(x_v7);
    let mut v9: Rc<str> = string_concat(&["data ", &*b_v3, ", template ", &*b_v8]);
    v9
}
fn type_kinds_text_349(mut rows_v0: Rc<UH12>) -> Rc<str> {
    let k_v1: US16 = US16::US16_TypeKind;
    let x_v2: i32 = count_kind_342(rows_v0.clone(), k_v1);
    let b_v3: Rc<str> = format_real_248(x_v2);
    let k_v6: US16 = US16::US16_TestKind;
    let x_v7: i32 = count_kind_342(rows_v0, k_v6);
    let b_v8: Rc<str> = format_real_248(x_v7);
    let mut v9: Rc<str> = string_concat(&[", type ", &*b_v3, ", test ", &*b_v8]);
    v9
}
fn kinds_line_339(mut rows_v0: Rc<UH12>) -> Rc<str> {
    let x_v1: i32 = code_excess_340(rows_v0.clone());
    let b_v2: Rc<str> = format_real_248(x_v1);
    let k_v5: US16 = US16::US16_CodeKind;
    let code_v6: i32 = count_kind_342(rows_v0.clone(), k_v5);
    let over_v7: i32 = count_over_code_344(rows_v0.clone());
    let a_v8: Rc<str> = code_text_346(code_v6, over_v7);
    let b_v9: Rc<str> = data_kinds_text_348(rows_v0.clone());
    let b_v11: Rc<str> = type_kinds_text_349(rows_v0);
    let mut v13: Rc<str> = string_concat(&[&*a_v8, &*b_v9, &*b_v11, ", excess ", &*b_v2, " (gated)"]);
    v13
}
fn method350(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(v2, v3) => {
            let mut v2: Rc<str> = v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method350(v3, s_v1);
            let mut v5: bool = &*v2 != "";
            if v5 {
                Rc::new(UH0::UH0_Cons(v2, v4))
            } else {
                v4
            }
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn kind_named_354(mut v0: Rc<str>) -> US16 {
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
fn row_of_353(mut s_v0: Rc<str>, mut v1: Rc<str>, mut v2: i32) -> (US16, bool, i32) {
    let mut v3: US16 = kind_named_354(s_v0);
    let mut v4: bool = &*v1 == "1";
    (v3, v4, v2)
}
fn method356(mut v0: Rc<UH3>, mut v1: i32) -> i32 {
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
                let s_v10: i32 = if v6 {
                    let mut v7: i32 = v1.wrapping_mul(10i32);
                    let mut v8: i32 = v2.wrapping_sub(48i32);
                    let mut v9: i32 = v7.wrapping_add(v8);
                    v9
                } else {
                    v1
                };
                (v0, v1) = (v3, s_v10);
                continue;
            }
            UH3::UH3_Nil => {
                return v1;
            }
        }
    }
}
fn digits_value_355(mut backend_v0: Rc<str>) -> i32 {
    let backend_v1: Rc<Vec<char>> = Rc::new((&*backend_v0).chars().collect());
    let backend_v2: Rc<Vec<char>> = Rc::new((backend_v1).as_ref().iter().rev().cloned().collect::<Vec<_>>());
    let backend_v3: usize = (backend_v2).len();
    let x_v4: i32 = ((backend_v3) as i32);
    let i_v5: i32 = 0i32;
    let acc_v6: Rc<UH3> = { thread_local!{ static CASE: Rc<UH3> = Rc::new(UH3::UH3_Nil); } CASE.with(|case| case.clone()) };
    let mut v7: Rc<UH3> = method56(backend_v2, x_v4, i_v5, acc_v6);
    let s_v8: i32 = 0i32;
    method356(v7, s_v8)
}
fn kind_row_of_352(mut s_v0: Rc<str>) -> (US16, bool, i32) {
    let separator_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator_v1, s_v0);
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
                            let excess_v9: i32 = digits_value_355(s_v7);
                            row_of_353(name_v3, flag_v5, excess_v9)
                        }
                        _ => {
                            let excess_v13: i32 = 0i32;
                            let (mut v14, mut v15, mut v16): (US16, bool, i32) = row_of_353(name_v3, flag_v5, excess_v13);
                            (v14, v15, v16)
                        }
                    }
                }
                _ => {
                    let flag_v20: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("0"); } LIT.with(|lit| lit.clone()) };
                    let excess_v21: i32 = 0i32;
                    let (mut v22, mut v23, mut v24): (US16, bool, i32) = row_of_353(name_v3, flag_v20, excess_v21);
                    (v22, v23, v24)
                }
            }
        }
        _ => {
            let name_v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("code"); } LIT.with(|lit| lit.clone()) };
            let flag_v29: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("0"); } LIT.with(|lit| lit.clone()) };
            let excess_v30: i32 = 0i32;
            let (mut v31, mut v32, mut v33): (US16, bool, i32) = row_of_353(name_v28, flag_v29, excess_v30);
            (v31, v32, v33)
        }
    };
    (v34, v35, v36)
}
fn method351(mut v0: Rc<UH0>, mut s_v1: Rc<UH12>) -> Rc<UH12> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(line_v2, v3) => {
            let line_v2: Rc<str> = line_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH12> = method351(v3, s_v1);
            let (mut v5, mut v6, mut v7): (US16, bool, i32) = kind_row_of_352(line_v2);
            Rc::new(UH12::UH12_Cons(v5, v6, v7, v4))
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn kinds_line_of_rows_338(mut s_v0: Rc<str>) -> Rc<str> {
    let separator_v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<UH0> = split_list_36(separator_v1, s_v0);
    let s_v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = method350(v2, s_v3);
    let s_v5: Rc<UH12> = { thread_local!{ static CASE: Rc<UH12> = Rc::new(UH12::UH12_Nil); } CASE.with(|case| case.clone()) };
    let rows_v6: Rc<UH12> = method351(v4, s_v5);
    kinds_line_339(rows_v6)
}
fn method363(mut v0: Rc<UH12>, mut v1: Rc<UH12>) -> Rc<UH12> {
    loop {
        match Rc::unwrap_or_clone(v0) {
            UH12::UH12_Cons(v2, v3, v4, v5) => {
                let mut v2: US16 = v2;
                let mut v3: bool = v3;
                let mut v4: i32 = v4;
                let mut v5: Rc<UH12> = v5;
                let s_v6: Rc<UH12> = Rc::new(UH12::UH12_Cons(v2, v3, v4, v1));
                (v0, v1) = (v5, s_v6);
                continue;
            }
            UH12::UH12_Nil => {
                return v1;
            }
        }
    }
}
fn body_kind_367(mut nominals_v0: Rc<UH0>, mut ls_v1: Rc<UH0>) -> US16 {
    let text_v2: Rc<str> = joined_lines_175(ls_v1.clone());
    let mut v3: bool = data_literal_189(nominals_v0.clone(), text_v2.clone());
    let mut v5: bool = if v3 {
        true
    } else {
        structural_212(nominals_v0, ls_v1, text_v2.clone())
    };
    if v5 {
        US16::US16_DataKind
    } else {
        let mut v7: bool = template_221(text_v2);
        if v7 {
            US16::US16_TemplateKind
        } else {
            US16::US16_CodeKind
        }
    }
}
fn header_kind_366(mut nominals_v0: Rc<UH0>, mut lines_v1: &Rc<UH0>) -> US16 {
    let mut v2: US14 = split_header_224(lines_v1);
    match v2 {
        US14::US14_Body(body_v3) => {
            let body_v3: Rc<UH0> = body_v3;
            body_kind_367(nominals_v0, body_v3)
        }
        US14::US14_NoHeader => {
            US16::US16_CodeKind
        }
    }
}
fn test_or_type_368(mut s_v0: Rc<str>) -> US17 {
    let mut v1: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("///>"); } LIT.with(|lit| lit.clone()) };
    let mut v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from(":#"); } LIT.with(|lit| lit.clone()) };
    let mut v3: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let mut v4: Rc<UH0> = Rc::new(UH0::UH0_Cons(v2, v3));
    let prefixes_v5: Rc<UH0> = Rc::new(UH0::UH0_Cons(v1, v4));
    let mut v6: bool = starts_with_any_205(prefixes_v5, s_v0.clone());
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
        let v22: bool = starts_with_any_205(prefixes_v21, s_v0);
        if v22 {
            let v23: US16 = US16::US16_TypeKind;
            US17::US17_Some(v23)
        } else {
            US17::US17_None
        }
    }
}
fn classify_365(mut nominals_v0: Rc<UH0>, mut s_v1: Rc<str>) -> US16 {
    let separator_v2: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let lines_v3: Rc<UH0> = split_list_36(separator_v2, s_v1);
    let lines_v4: Rc<UH0> = undocumented_233(lines_v3);
    let code_v5: Rc<str> = joined_lines_175(lines_v4.clone());
    let mut v6: US17 = test_or_type_368(code_v5);
    match v6 {
        US17::US17_None => {
            header_kind_366(nominals_v0, &lines_v4)
        }
        US17::US17_Some(k_v7) => {
            let k_v7: US16 = k_v7;
            k_v7
        }
    }
}
fn row_for_364(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut v2: i32, mut block_v3: Rc<str>, mut k_v4: i32) -> (US16, bool, i32) {
    let mut v5: i32 = ruled_weight_81(tlds_v0, nominals_v1.clone(), block_v3.clone());
    let mut v6: i32 = cell_limit_245(k_v4);
    let mut v7: i32 = weight_value_87(v6);
    let gap_v8: i32 = v5.wrapping_sub(v7);
    let mut v9: US16 = classify_365(nominals_v1, block_v3);
    let v10: bool = gap_v8 > 0i32;
    let mut v11: i32 = if v10 {
        gap_v8
    } else {
        0i32
    };
    (v9, v10, v11)
}
fn kinds_from_362(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut v2: Rc<UH5>, mut k_v3: i32, mut v4: Rc<UH12>) -> Rc<UH12> {
    loop {
        match Rc::unwrap_or_clone(v2) {
            UH5::UH5_Cons(b_v7, b_v8, bs_v9) => {
                let b_v7: i32 = b_v7;
                let b_v8: Rc<str> = b_v8;
                let bs_v9: Rc<UH5> = bs_v9;
                let k_v10: i32 = k_v3.wrapping_add(1i32);
                let (mut v11, mut v12, mut v13): (US16, bool, i32) = row_for_364(tlds_v0.clone(), nominals_v1.clone(), b_v7, b_v8, k_v3);
                let acc_v14: Rc<UH12> = Rc::new(UH12::UH12_Cons(v11, v12, v13, v4));
                (v2, k_v3, v4) = (bs_v9, k_v10, acc_v14);
                continue;
            }
            UH5::UH5_Nil => {
                let s_v5: Rc<UH12> = { thread_local!{ static CASE: Rc<UH12> = Rc::new(UH12::UH12_Nil); } CASE.with(|case| case.clone()) };
                return method363(v4, s_v5);
            }
        }
    }
}
fn kinds_361(mut tlds_v0: US4, mut nominals_v1: Rc<UH0>, mut source_v2: Rc<str>) -> Rc<UH12> {
    let bs_v3: Rc<UH5> = blocks_252(source_v2);
    let k_v4: i32 = 1i32;
    let acc_v5: Rc<UH12> = { thread_local!{ static CASE: Rc<UH12> = Rc::new(UH12::UH12_Nil); } CASE.with(|case| case.clone()) };
    kinds_from_362(tlds_v0, nominals_v1, bs_v3, k_v4, acc_v5)
}
fn kind_name_370(mut v0: US16) -> Rc<str> {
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
fn method369(mut v0: Rc<UH12>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH12::UH12_Cons(k_v2, v3, x_v4, v5) => {
            let k_v2: US16 = k_v2;
            let mut v3: bool = v3;
            let x_v4: i32 = x_v4;
            let mut v5: Rc<UH12> = v5;
            let mut v6: Rc<UH0> = method369(v5, s_v1);
            let a_v7: Rc<str> = kind_name_370(k_v2);
            let b_v10: Rc<str> = if v3 {
                let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t1\t"); } LIT.with(|lit| lit.clone()) };
                v8
            } else {
                let mut v9: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\t0\t"); } LIT.with(|lit| lit.clone()) };
                v9
            };
            let b_v12: Rc<str> = format_real_248(x_v4);
            let mut v13: Rc<str> = string_concat(&[&*a_v7, &*b_v10, &*b_v12]);
            Rc::new(UH0::UH0_Cons(v13, v6))
        }
        UH12::UH12_Nil => {
            s_v1
        }
    }
}
fn kind_rows_360(mut tlds_v0: US4, mut text_v1: Rc<str>, mut source_v2: Rc<str>) -> Rc<str> {
    let nominals_v3: Rc<UH0> = wire_list_74(text_v1);
    let mut v4: Rc<UH12> = kinds_361(tlds_v0, nominals_v3, source_v2);
    let s_v5: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let backend_v6: Rc<UH0> = method369(v4, s_v5);
    let acc_v7: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v8: i32 = 0i32;
    let mut v9: i32 = method26(acc_v7.clone(), backend_v6, s_v8);
    let backend_v10: Rc<Vec<Rc<str>>> = Rc::new(acc_v7.borrow().clone());
    let items_v11: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v10).as_ref().clone()));
    let mut v12: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let mut v13: Rc<str> = Rc::<str>::from((*items_v11.borrow()).join(&*v12));
    v13
}
fn kind_rows_wire_359(mut nominals_v0: Rc<str>, mut source_v1: Rc<str>) -> Rc<str> {
    let tlds_v2: US4 = US4::US4_Iana;
    kind_rows_360(tlds_v2, nominals_v0, source_v1)
}
fn kind_rows_358(mut backend_v0: Rc<str>) -> Rc<str> {
    let mut v2: Result<Vec<u8>, std::io::Error> = std::fs::read(&*backend_v0);
    let mut v4: Vec<u8> = v2.unwrap();
    let bytes_v5: Vec<u8> = method44(v4);
    let mut v7: Result<std::string::String, std::string::FromUtf8Error> = std::string::String::from_utf8(bytes_v5);
    let mut backend_v9: std::string::String = v7.unwrap();
    let source_v11: Rc<str> = Rc::<str>::from(String::as_str(&backend_v9));
    let nominals_v12: Rc<str> = nominals_of_45(backend_v0, source_v11.clone());
    kind_rows_wire_359(nominals_v12, source_v11)
}
fn method357(mut v0: Rc<UH0>, mut s_v1: Rc<UH0>) -> Rc<UH0> {
    match Rc::unwrap_or_clone(v0) {
        UH0::UH0_Cons(path_v2, v3) => {
            let path_v2: Rc<str> = path_v2;
            let mut v3: Rc<UH0> = v3;
            let mut v4: Rc<UH0> = method357(v3, s_v1);
            let mut v5: Rc<str> = kind_rows_358(path_v2);
            Rc::new(UH0::UH0_Cons(v5, v4))
        }
        UH0::UH0_Nil => {
            s_v1
        }
    }
}
fn kinds_line_337(mut v0: Rc<UH0>) -> Rc<str> {
    let s_v1: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
    let backend_v2: Rc<UH0> = method357(v0, s_v1);
    let acc_v3: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new(Vec::new()));
    let s_v4: i32 = 0i32;
    let mut v5: i32 = method26(acc_v3.clone(), backend_v2, s_v4);
    let backend_v6: Rc<Vec<Rc<str>>> = Rc::new(acc_v3.borrow().clone());
    let items_v7: Rc<RefCell<Vec<Rc<str>>>> = Rc::new(RefCell::new((backend_v6).as_ref().clone()));
    let mut v8: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("\n"); } LIT.with(|lit| lit.clone()) };
    let rows_v9: Rc<str> = Rc::<str>::from((*items_v7.borrow()).join(&*v8));
    kinds_line_of_rows_338(rows_v9)
}
fn refused_371(mut x_v0: i32) -> i32 {
    let b_v1: Rc<str> = format_real_248(x_v0);
    let backend_v3: Rc<str> = string_concat(&["cell-budget: ", &*b_v1, " definition(s) over the cell budget; split them"]);
    eprintln!("{}", backend_v3);
    1i32
}
fn spiral_main() -> i32 {
    let index_v0: i32 = 0i32;
    let args_v1: Rc<UH0> = arguments_from_0(index_v0);
    warned_stale_3();
    let i_v2: i32 = 0i32;
    let mut v3: Rc<dyn Fn(Rc<UH0>) -> US3> = method27(i_v2);
    let body_v4: US3 = v3(args_v1.clone());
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
        let body_v10: US3 = v9(args_v1.clone());
        let mut v11: bool = match body_v10 {
            US3::US3_None => {
                true
            }
            _ => {
                false
            }
        };
        let check_v12: bool = v11 != true;
        let i_v13: i32 = 0i32;
        let mut v14: Rc<dyn Fn(Rc<UH0>) -> US3> = method30(i_v13);
        let body_v15: US3 = v14(args_v1.clone());
        let v16: bool = match body_v15 {
            US3::US3_None => {
                true
            }
            _ => {
                false
            }
        };
        let granular_v17: bool = v16 != true;
        let s_v18: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let v19: Rc<UH0> = method31(args_v1, s_v18);
        let s_v20: Rc<UH0> = { thread_local!{ static CASE: Rc<UH0> = Rc::new(UH0::UH0_Nil); } CASE.with(|case| case.clone()) };
        let files_v21: Rc<UH0> = method32(v19, s_v20);
        let s_v22: Rc<UH2> = { thread_local!{ static CASE: Rc<UH2> = Rc::new(UH2::UH2_Nil); } CASE.with(|case| case.clone()) };
        let rows_v23: Rc<UH2> = method39(granular_v17, files_v21.clone(), s_v22);
        method326(rows_v23.clone());
        let s_v24: i32 = 0i32;
        let files_v25: i32 = method327(files_v21.clone(), s_v24);
        let backend_v26: Rc<str> = report_line_328(rows_v23.clone(), files_v25);
        println!("{}", backend_v26);
        if granular_v17 {
            let backend_v27: Rc<str> = kinds_line_337(files_v21);
            println!("{}", backend_v27);
            ()
        };
        let kind_v28: Rc<str> = { thread_local!{ static LIT: Rc<str> = Rc::<str>::from("over_budget"); } LIT.with(|lit| lit.clone()) };
        let over_v29: i32 = count_of_332(kind_v28, rows_v23);
        let v31: bool = if check_v12 {
            let v30: bool = over_v29 > 0i32;
            v30
        } else {
            false
        };
        if v31 {
            refused_371(over_v29)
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
