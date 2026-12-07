use std::{
    cmp::Reverse,
    collections::{BTreeMap, BinaryHeap},
    println,
};

fn main() {
    let input = std::fs::read_to_string("in.txt").unwrap();
    // let input = std::fs::read_to_string("example.txt").unwrap();

    let mut counts = BTreeMap::<u32, u64>::new();

    for n in input.split_ascii_whitespace() {
        let n = n.parse::<u32>().unwrap();
        *counts.entry(n).or_default() += 1;
    }

    let mut heap = BinaryHeap::from_iter(counts.iter().map(|(a, b)| (b, a)));

    let mut res1 = 1;
    for _ in 0..3 {
        let (_, id) = heap.pop().unwrap();
        res1 *= id;
    }

    println!("{res1}");

    let mut heap = BinaryHeap::from_iter(counts.into_iter().map(|(a, b)| Reverse((b, a))));

    let mut res2 = 1;
    for _ in 0..3 {
        let Reverse((_, id)) = heap.pop().unwrap();
        res2 *= id;
    }

    println!("{res2}");
}
