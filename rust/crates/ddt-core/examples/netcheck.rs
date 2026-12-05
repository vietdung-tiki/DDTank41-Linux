//! Prints what ~/.cache/ddt-netcheck/Program.cs prints with .NET 8, to diff the two.
use ddt_core::net::{net_sort_by, NetDict, NetRandom};

fn fmt_double(d: f64) -> String {
    // .NET "R" format: shortest round-trip, like Rust's Display (but .NET writes E-notation below 1e-5).
    format!("{d}")
}

fn main() {
    for seed in [0, 1, 42, -7, 123456789, i32::MIN, i32::MAX] {
        let mut r = NetRandom::new(seed);
        let mut s = format!("seed {seed}:");
        for _ in 0..5 { s += &format!(" {}", r.next()); }
        for _ in 0..5 { s += &format!(" {}", r.next_max(100)); }
        for _ in 0..5 { s += &format!(" {}", r.next_range(-50, 50)); }
        s += &format!(" {}", r.next_range(i32::MIN, i32::MAX));
        s += &format!(" {}", fmt_double(r.next_double()));
        let mut b = [0u8; 4];
        r.next_bytes(&mut b);
        s += &format!(" {}", b.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
        println!("{s}");
    }
    let mut rr = NetRandom::new(5);
    for n in [2, 3, 10, 16, 17, 40, 200, 1000] {
        let mut l: Vec<(i32, i32)> = (0..n).map(|i| (rr.next_max(n / 3 + 1), i)).collect();
        net_sort_by(&mut l, |a, b| a.0.cmp(&b.0) as i32);
        println!("sort {n}: {}", l.iter().map(|x| x.1.to_string()).collect::<Vec<_>>().join(","));
    }
    let mut d = NetDict::new();
    for k in 1..=4 { d.insert(k, k); }
    d.remove(&2); d.remove(&3); d.insert(5, 5); d.insert(6, 6);
    println!("dict: {}", d.keys().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
}
