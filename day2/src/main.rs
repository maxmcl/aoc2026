#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd)]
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

    fn move_to(&mut self, next: Color) -> usize {
        let distance = {
            let next_num = next as u8;
            let self_num = *self as u8;
            if next > *self {
                next_num - self_num
            } else {
                Color::Violet as u8 - self_num + next_num
            }
        } as usize;
        *self = next;
        distance
    }
}

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("Invalid color: {value}"),
        }
    }
}

fn main() {
    let file = std::fs::read_to_string(std::env::args().nth(1).expect("path to input"))
        .expect("valid file");
    let program = file.trim_end().chars().map(Color::from);
    let mut color = Color::new();
    let mut distance = 0;
    for next in program {
        distance += color.move_to(next);
    }
    println!("{distance}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_to() {
        assert_eq!(Color::Red.move_to(Color::Violet), 5);
        assert_eq!(Color::Violet.move_to(Color::Red), 1);

        assert_eq!(Color::Orange.move_to(Color::Blue), 3);
        assert_eq!(Color::Blue.move_to(Color::Orange), 3);

        assert_eq!(Color::Red.move_to(Color::Red), 6);
    }
}
