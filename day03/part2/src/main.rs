use std::{env::args, fs};

struct Input {
    forest: Vec<Vec<bool>>,
}
impl Input {
    pub fn parse(input: &str) -> Self {
        let mut rows = Vec::new();
        for line in input.lines() {
            let mut row = Vec::new();
            for char in line.chars() {
                match char {
                    '.' => row.push(false),
                    '#' => row.push(true),
                    c => println!("Ignoring '{c}'"),
                }
            }
            rows.push(row);
        }

        Input { forest: rows }
    }
    pub fn height(&self) -> usize {
        self.forest.len()
    }
    pub fn width(&self) -> usize {
        self.forest.get(0).map(|row| row.len()).unwrap_or(0)
    }
    pub fn has_tree_at(&self, coordinates: (usize, usize)) -> bool {
        self.forest[coordinates.0][coordinates.1]
    }
}

fn main() {
    let input = Input::parse(&fs::read_to_string(args().nth(1).expect("requires arg")).unwrap());

    let max_square_size = usize::min(input.height(), input.width());

    let mut number_of_squares = 0;

    for size in 1..max_square_size {
        println!("Checking squares of size {size}");

        // Scan the square left to right
        for x in 0..input.width() - size {
            // Scan the square right to left
            for y in 0..input.height() - size {
                for offset in 0..size {
                    let top_left = (x, y + offset);
                    let top_right = (x + offset, y + size);
                    let bottom_left = (x + size - offset, y);
                    let bottom_right = (x + size, y + size - offset);

                    if input.has_tree_at(top_left)
                        && input.has_tree_at(top_right)
                        && input.has_tree_at(bottom_left)
                        && input.has_tree_at(bottom_right)
                    {
                        number_of_squares += 1;
                    }
                }
            }
        }
    }

    println!("{number_of_squares}");
}
