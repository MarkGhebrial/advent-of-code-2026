use std::{collections::HashMap, env::args, fs};

fn parse_input(input: &str) -> impl Iterator<Item = i32> {
    input
        .lines()
        .map(|line| line.trim().parse::<i32>().expect("invalid input"))
}

fn main() {
    // Map the number to the amount of times it occurs in the input
    let mut occurrences: HashMap<i32, i32> = HashMap::new();

    for number in parse_input(&fs::read_to_string(args().nth(1).expect("argument required: input path")).unwrap()) {
        match occurrences.get_mut(&number) {
            Some(count) => *count += 1,
            None => {
                occurrences.insert(number, 1);
            }
        }
    }

    let mut a = occurrences.into_iter().collect::<Vec<(i32, i32)>>();
    a.sort_by_key(|a| a.1);

    println!("low indexes: {:?}", &a[0..3]);

    let answer = a[0..3].iter()
        .map(|tuple| tuple.0)
        .reduce(|multiple, next| multiple * next)
        .unwrap();

    println!("{}", answer)
}
