use std::{
    collections::HashMap,
    fs::{self},
};

fn main() {
    let puzzle = fs::read_to_string("inputs/day01.txt").expect("file doesn't exist owo");
    let mut numbers: Vec<u32> = puzzle
        .split_whitespace()
        .map(|s| s.parse())
        .collect::<Result<Vec<u32>, _>>()
        .unwrap();
    numbers.sort();
    numbers.reverse();

    let mut c: HashMap<u32, usize> = HashMap::new();
    for &num in &numbers {
        *c.entry(num).or_insert(0) += 1;
    }

    let mut counted_nums: Vec<(u32, usize)> = c.into_iter().collect();
    counted_nums.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    let most_occuring_nums: Vec<u32> = counted_nums[counted_nums.len() - 3..counted_nums.len()]
        .iter()
        .map(|pair| pair.0 as u32)
        .collect();

    println!("{most_occuring_nums:?}");

    let foo: u32 = most_occuring_nums.into_iter().product();

    println!("{foo:?}");
}
