use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::Instant;
use zerotrie::{ZeroTrieExtendedCapacity, ZeroTrieSimpleAscii};

fn fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

struct Stat {
    min: f64,
    median: f64,
    max: f64,
}

fn measure<F: FnMut() -> usize>(samples: usize, ops: usize, mut f: F) -> Stat {
    for _ in 0..3 {
        black_box(f());
    }
    let mut v: Vec<f64> = (0..samples)
        .map(|_| {
            let t = Instant::now();
            black_box(f());
            t.elapsed().as_nanos() as f64 / ops as f64
        })
        .collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Stat { min: v[0], median: v[v.len() / 2], max: v[v.len() - 1] }
}

fn row(variant: &str, op: &str, ops: usize, s: &Stat) {
    println!("bench\t{variant}\t{op}\tops={ops}\tmin_ns={:.2}\tmedian_ns={:.2}\tmax_ns={:.2}", s.min, s.median, s.max);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: zerotrie-baseline <keyset file> <out dir> [samples]");
        std::process::exit(2);
    }
    let samples: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(31);
    let text = std::fs::read_to_string(&args[1]).expect("keyset");
    let keys: Vec<&str> = text.lines().map(str::trim).filter(|k| !k.is_empty() && k.is_ascii()).collect();
    let map: BTreeMap<&str, usize> = keys.iter().map(|k| (*k, 0usize)).collect();
    let map: BTreeMap<&str, usize> = map.keys().enumerate().map(|(i, k)| (*k, i)).collect();
    let n = map.len();
    let misses: Vec<String> = map.keys().map(|k| format!("{k}~")).filter(|k| !map.contains_key(k.as_str())).collect();
    println!("keyset\tkeys={n}\tkey_bytes={}\tmisses={}", map.keys().map(|k| k.len()).sum::<usize>(), misses.len());

    let build_simple = || map.iter().map(|(k, v)| (k.as_bytes(), *v)).collect::<ZeroTrieSimpleAscii<Vec<u8>>>();
    let build_ext = || map.iter().map(|(k, v)| (k.as_bytes(), *v)).collect::<ZeroTrieExtendedCapacity<Vec<u8>>>();
    let simple = build_simple();
    let ext = build_ext();
    std::fs::write(format!("{}/simple_ascii.bin", args[2]), simple.as_bytes()).expect("write simple");
    std::fs::write(format!("{}/extended_capacity.bin", args[2]), ext.as_bytes()).expect("write ext");
    println!("trie\tsimple_ascii\tbytes={}\tfnv64={:016x}", simple.byte_len(), fnv64(simple.as_bytes()));
    println!("trie\textended_capacity\tbytes={}\tfnv64={:016x}", ext.byte_len(), fnv64(ext.as_bytes()));

    let mut wrong = 0usize;
    for (k, v) in &map {
        if simple.get(k) != Some(*v) { wrong += 1; }
        if ext.get(k) != Some(*v) { wrong += 1; }
    }
    for k in &misses {
        if simple.get(k).is_some() || ext.get(k).is_some() { wrong += 1; }
    }
    let iter_simple: Vec<(String, usize)> = simple.iter().collect();
    let iter_ext: Vec<(Vec<u8>, usize)> = ext.iter().collect();
    let expected: Vec<(String, usize)> = map.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    let expected_bytes: Vec<(Vec<u8>, usize)> = map.iter().map(|(k, v)| (k.as_bytes().to_vec(), *v)).collect();
    if iter_simple != expected { wrong += 1; }
    if iter_ext != expected_bytes { wrong += 1; }
    println!("check\twrong={wrong}");
    if wrong != 0 { std::process::exit(1); }

    row("simple_ascii", "build", n, &measure(samples.min(11), n, || build_simple().byte_len()));
    row("extended_capacity", "build", n, &measure(samples.min(11), n, || build_ext().byte_len()));
    let hits: Vec<&str> = map.keys().copied().collect();
    row("simple_ascii", "get_hit", n, &measure(samples, n, || hits.iter().filter_map(|k| simple.get(black_box(k))).sum()));
    row("extended_capacity", "get_hit", n, &measure(samples, n, || hits.iter().filter_map(|k| ext.get(black_box(k))).sum()));
    row("simple_ascii", "get_miss", misses.len(), &measure(samples, misses.len(), || misses.iter().filter(|k| simple.get(black_box(k.as_str())).is_some()).count()));
    row("extended_capacity", "get_miss", misses.len(), &measure(samples, misses.len(), || misses.iter().filter(|k| ext.get(black_box(k.as_str())).is_some()).count()));
    row("simple_ascii", "iter", n, &measure(samples, n, || simple.iter().map(|(k, v)| k.len() + v).sum()));
    row("extended_capacity", "iter", n, &measure(samples, n, || ext.iter().map(|(k, v)| k.len() + v).sum()));
}
