use std::{
    env::args,
    fs,
    ops::{Index, IndexMut},
};

#[derive(Debug, Clone, Copy)]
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
            _ => return None,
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
            _ => unreachable!("invariant: self.value is in range 0..=5"),
        }
    }

    pub fn furthest_colors(&self) -> [Self; 6] {
        let mut a: [Self; 6] = [
            Self { value: 5 },
            Self { value: 4 },
            Self { value: 3 },
            Self { value: 2 },
            Self { value: 1 },
            Self { value: 0 },
        ];
        a.rotate_right(self.value as usize + 1);
        a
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

struct ColorCounts {
    counts: [usize; 6],
}
impl ColorCounts {
    pub fn new() -> Self {
        Self { counts: [0; 6] }
    }
    pub fn from_input(input: impl Iterator<Item = Color>) -> Self {
        let mut out = Self::new();

        for color in input {
            out[color] += 1;
        }
        out
    }

    pub fn has_nonzero_count(&self) -> bool {
        for count in self.counts {
            if count != 0 {
                return true;
            }
        }
        false
    }
}
impl Index<Color> for ColorCounts {
    type Output = usize;

    fn index(&self, index: Color) -> &Self::Output {
        &self.counts[index.value as usize]
    }
}
impl IndexMut<Color> for ColorCounts {
    fn index_mut(&mut self, index: Color) -> &mut Self::Output {
        &mut self.counts[index.value as usize]
    }
}

fn parse_input(input: String) -> impl Iterator<Item = Color> {
    input
        .into_bytes()
        .into_iter()
        .filter_map(|b| Color::from_char(b))
}

// Algorithm:
/*
Greedily choose the furthest color with a nonzero count.
Wait that's actually the provided answer :)
*/

fn main() {
    let input = parse_input(fs::read_to_string(args().nth(1).expect("requires arg")).unwrap());

    let mut color_counts = ColorCounts::from_input(input);

    let mut distance = 0;
    let mut current_color = Color::from_char(b'r').unwrap();
    loop {
        let mut next_color = None;
        for color in current_color.furthest_colors() {
            if color_counts[color] != 0 {
                color_counts[color] -= 1;
                next_color = Some(color);
                break;
            }
        }
        let Some(next_color) = next_color else {
            break; // The moves have been exhausted. Break out of the loop
        };

        let step = current_color.distance_to(&next_color);
        println!(
            "going from {} to {}, a distance of {}",
            current_color.to_char(),
            next_color.to_char(),
            step
        );
        distance += step;
        current_color = next_color;
    }

    println!("{}", distance);
}
