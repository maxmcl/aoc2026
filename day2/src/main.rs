#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Debug)]
enum Color {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Color {
    fn new() -> Self {
        Color::Red
    }

    fn as_index(&self) -> usize {
        *self as usize - 1
    }

    fn move_back(&mut self) {
        use Color::*;
        *self = match *self {
            Red => Violet,
            Orange => Red,
            Yellow => Orange,
            Green => Yellow,
            Blue => Green,
            Violet => Blue,
        }
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        use Color::*;
        match value {
            'r' => Red,
            'o' => Orange,
            'y' => Yellow,
            'g' => Green,
            'b' => Blue,
            'v' => Violet,
            _ => panic!("Invalid color: {value}"),
        }
    }
}

fn main() {
    let file = std::fs::read_to_string(std::env::args().nth(1).expect("path to input"))
        .expect("valid file");
    let mut color_to_count = [0_usize; 6];
    for color in file.trim_end().chars().map(Color::from) {
        color_to_count[color.as_index()] += 1
    }

    let mut color = Color::new();
    let mut distance = 0;
    'outter: loop {
        /* Maximizing the distance means searching from the same color, backwards,
        until all colors have been checked once */
        for shift in (1..=6_usize).rev() {
            let index = color.as_index();
            if color_to_count[index] > 0 {
                distance += shift;
                color_to_count[index] -= 1;
                continue 'outter;
            }
            color.move_back();
        }
        if color_to_count.iter().any(|&count| count > 0) {
            panic!(
                "Failed to find move from {color:?} but color_to_count is not empty: {color_to_count:?}",
            );
        }
        break;
    }
    println!("{distance}");
}
