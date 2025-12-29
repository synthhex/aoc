use std::collections::HashMap;
use itertools::{Itertools, izip};

// --- Part 1 ---
pub fn puzzle_one(input: &InputType) -> String {
    let (left, right) = input;

    let mut total = 0 as i32;

    for (l, r) in izip!(left.iter().sorted(), right.iter().sorted()) {
        total += (l - r).abs() as i32;
    }

    total.to_string()
}

// --- Part 2 ---
pub fn puzzle_two(input: &InputType) -> String {    
    let (left, right) = input;

    let mut occurences = HashMap::<i32, i32>::new();
    
    for &r in right {
        *occurences.entry(r).or_insert(0) += 1;
    }

    let mut total = 0 as i32;

    for l in left {
        total += l * occurences.get(l).unwrap_or(&0);
    }

    total.to_string()
}

// --- Input Parsing ---
pub type InputType = (Vec<i32>, Vec<i32>);
pub fn parse_text(content: &str) -> Option<InputType>  {
    if content.is_empty() {
        return None;
    }

    let lines: Vec<&str> = content
        .split("\n")
        .collect();

    let mut left = Vec::<i32>::new();
    let mut right = Vec::<i32>::new();

    for line in lines {
        let (l, r): (&str, &str) = line.split_once("   ")
            .unwrap();
        left.push(l.parse().unwrap());
        right.push(r.parse().unwrap());
    }

    Some((left, right))
}