use std::{collections::HashMap, iter};

fn main() {
    let input = std::fs::read_to_string("in.txt").unwrap();
    // let input = "roygbvroygbvroygbv";

    let prog = input.as_bytes().iter().map(to_seq).collect::<Vec<_>>();

    let res1 = distance(&prog);
    println!("{res1}");

    let mut counts: HashMap<u8, i64> = HashMap::new();
    for b in prog {
        *counts.entry(b).or_default() += 1;
    }

    let mut prog2 = Vec::new();
    for i in iter::once(0).chain((1..6).rev()) {
        if let Some(c) = counts.get(&i) {
            prog2.extend(iter::repeat_n(i, *c as usize));
        }
    }
    let res2 = distance(&prog2);
    println!("{res2}");
}

fn distance(prog: &[u8]) -> i64 {
    let mut res: i64 = 0;
    prog.iter().fold(0, |prev, &b| {
        let b = b as i64;
        res += if b > prev { b - prev } else { b - prev + 6 };
        b
    });

    res
}

fn to_seq(b: &u8) -> u8 {
    match b {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}
