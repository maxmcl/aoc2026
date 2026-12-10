type Pos = isize;
#[derive(Debug, Eq, PartialEq, Hash, Copy, Clone)]
struct Coord {
    x: Pos,
    y: Pos,
}

impl Coord {
    fn shift_right(&self, shift: isize) -> Self {
        let mut out = *self;
        out.y += shift;
        out
    }
    fn shift_down(&self, shift: isize) -> Self {
        let mut out = *self;
        out.x += shift;
        out
    }
    fn shift_down_right(&self, shift: isize) -> Self {
        self.shift_down(shift).shift_right(shift)
    }
}

#[derive(Debug, Default)]
struct Map(std::collections::HashSet<Coord>, isize);

impl From<&str> for Map {
    fn from(value: &str) -> Self {
        let mut curr = Coord { x: 0, y: 0 };
        let mut map = Self::default();
        for c in value.chars() {
            match c {
                '#' => {
                    map.0.insert(curr);
                }
                '.' => (),
                '\n' => {
                    curr.y = 0;
                    curr.x += 1;
                    continue;
                }
                _ => panic!("Invalid map char: {c}"),
            }
            curr.y += 1;
        }

        // curr.x is the number of lines, or side sizer
        map.1 = curr.x;

        map
    }
}

const SHIFTS: [fn(&Coord, isize) -> Coord; 3] = [
    Coord::shift_right,
    Coord::shift_down,
    Coord::shift_down_right,
];

impl Map {
    fn count_squares(&self) -> usize {
        let mut count = 0;
        /* A square is 4 tiles that are equally separated horizontally and vertically */
        for tile in &self.0 {
            for shift in 1..(self.1 - std::cmp::max(tile.x, tile.y)) {
                if SHIFTS.iter().all(|f| self.0.contains(&f(tile, shift))) {
                    count += 1;
                }
            }
        }
        count
    }
}

fn main() {
    let file = std::fs::read_to_string(std::env::args().nth(1).expect("path to input"))
        .expect("valid file");
    let map = Map::from(file.as_str());
    println!("{}", map.count_squares());
}
