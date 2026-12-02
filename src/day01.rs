use std::collections::{HashMap, HashSet};

use itertools::Itertools;

pub fn part1(input: &str) -> usize {
    let nums = input.lines().map(|l| {
        l.parse::<usize>().expect("input")
    });

    let mut map = HashMap::new();
    for i in nums {
        map.entry(i).and_modify(|count| *count = *count + 1).or_insert(1isize);
    }

    let iter = map.iter().sorted_by_key(|&(_, cnt)| -cnt);
    let elems = iter.take(3).map(|(&i, _)| i);
    elems.product()
}

pub fn part2(input: &str) -> usize {
    let nums = input.lines().map(|l| {
        l.parse::<usize>().expect("input")
    });

    let mut map = HashMap::new();
    for i in nums {
        map.entry(i).and_modify(|count| *count = *count + 1).or_insert(1isize);
    }

    let iter = map.iter().sorted_by_key(|&(_, cnt)| cnt);
    let elems = iter.take(3).map(|(&i, _)| i);
    elems.product()
}
