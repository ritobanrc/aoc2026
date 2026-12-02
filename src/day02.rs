use std::collections::HashMap;

pub fn part1(input: &str) -> usize {
    let mut dist = 0;
    let rainbow = ['r', 'o', 'y', 'g', 'b', 'v'];

    for c in input.trim().chars() {
        let current_color = dist % rainbow.len();
        let next_color = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("input"),
        };
        let offset = (6 + next_color - current_color) % 6;
        let additional_dist = if offset == 0 { 6 } else { offset };
        dist += additional_dist;
    }

    dist
}

pub fn part2(input: &str) -> isize {
    let rainbow = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut map: HashMap<_, _> = HashMap::from_iter(rainbow.into_iter().zip(std::iter::repeat(0)));

    for i in input.chars() {
        map.entry(i).and_modify(|count| *count = *count + 1).or_insert(1isize);
    }

    let mut dist = 0;
    let mut skip = 1;
    dist += 6 * map[&'r'];
    for c in rainbow[1..].iter().rev() {
        if map[c] != 0 {
            dist += 6 - skip;
            dist += 6 * (map[c] - 1);
            skip = 1;
        }  else {
            skip += 1;
        }
    }

    dist
}

