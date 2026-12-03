use std::{collections::HashMap, fs};

fn parse_input(input: &str) -> impl Iterator<Item = i32> {
    input
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("invalid input"))
}

fn main() {
    // Map the number to the amount of times it occurs in the input
    let mut occurrences: HashMap<i32, i32> = HashMap::new();

    for number in parse_input(&fs::read_to_string("../day1input.txt").unwrap()) {
        match occurrences.get_mut(&number) {
            Some(count) => *count += 1,
            None => {
                occurrences.insert(number, 1);
            }
        }
    }

    let mut top_three: [(i32, i32); 3] = [(0, 0); 3];

    // Find the three most common numbers
    for (number, count) in occurrences {
        for contender in top_three.iter_mut() {
            if count > contender.1 {
                *contender = (number, count);
                break; // Is this needed?
            }
        }
    }

    let answer = top_three.iter()
        .map(|tuple| tuple.0)
        .reduce(|multiple, next| multiple * next)
        .unwrap(); // We can unwrap because top_three is guaranteed to be populated

    println!("{}", answer)
}
