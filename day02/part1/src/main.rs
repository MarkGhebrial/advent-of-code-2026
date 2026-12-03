use std::{env::args, fs};

struct Color {
    value: i8,
}
impl Color {
    pub fn from_char(char: u8) -> Option<Self> {
        let value = match char {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => return None
        };
        Some(Self { value })
    }

    pub fn to_char(&self) -> char {
        match self.value {
            0 => 'r',
            1 => 'o',
            2 => 'y',
            3 => 'g',
            4 => 'b',
            5 => 'v',
            _ => unreachable!("invariant: self.value is in range 0..=5")
        }
    }

    /// How far the robot would have to move to go from self to other
    pub fn distance_to(&self, other: &Self) -> i32 {
        // There probably is a nicer way to do this
        let distance = (other.value - self.value) as i32;
        if distance < 1 {
            6 + distance
        } else if distance == 0 {
            6
        } else {
            distance
        }
    }
}

fn parse_input(input: String) -> impl Iterator<Item = Color> {
    input.into_bytes().into_iter().filter_map(|b| Color::from_char(b))
}

fn main() {
    let input = parse_input(fs::read_to_string(args().nth(1).expect("requires arg")).unwrap());

    let mut distance = 0;
    let mut current_color = Color::from_char(b'r').unwrap();
    for next_color in input {
        let step = current_color.distance_to(&next_color);
        println!("going from {} to {}, a distance of {}", current_color.to_char(), next_color.to_char(), step);
        distance += step;
        current_color = next_color;
    }

    println!("{}", distance);
}
