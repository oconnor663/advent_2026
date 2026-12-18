use arrayvec::ArrayVec;
use std::collections::HashSet;

const INPUT: &str = include_str!("../../input_09.txt");

const UP: usize = 0;
const DOWN: usize = 1;
const LEFT: usize = 2;
const RIGHT: usize = 3;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum YesNoMaybe {
    Yes,
    No,
    Maybe,
}
use YesNoMaybe::*;

impl YesNoMaybe {
    fn update(&mut self, other_val: YesNoMaybe) {
        match (*self, other_val) {
            (Yes, No) | (No, Yes) => panic!("contradiction!"),
            (Maybe, _) => {} // no-op
            (Yes | No, _) => *self = other_val,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct Point([YesNoMaybe; 4]);

impl Point {
    fn to_letter(self) -> u8 {
        match self.0 {
            [No, No, No, No] => b'#',
            [Yes, Yes, No, No] => b'|',
            [No, No, Yes, Yes] => b'-',
            [No, Yes, No, Yes] => b'F',
            [No, Yes, Yes, No] => b'7',
            [Yes, No, No, Yes] => b'L',
            [Yes, No, Yes, No] => b'J',
            _ => b'.',
        }
    }

    fn from_letter(letter: u8) -> Self {
        Self(match letter {
            b'.' => [Maybe; 4],
            b'#' => [No; 4],
            b'|' => [Yes, Yes, No, No],
            b'-' => [No, No, Yes, Yes],
            b'F' => [No, Yes, No, Yes],
            b'7' => [No, Yes, Yes, No],
            b'L' => [Yes, No, No, Yes],
            b'J' => [Yes, No, Yes, No],
            _ => unreachable!(),
        })
    }
}

impl std::ops::Deref for Point {
    type Target = [YesNoMaybe; 4];

    fn deref(&self) -> &[YesNoMaybe; 4] {
        &self.0
    }
}

impl std::ops::DerefMut for Point {
    fn deref_mut(&mut self) -> &mut [YesNoMaybe; 4] {
        &mut self.0
    }
}

#[test]
fn test_round_trip() {
    for b in ".#|-F7LJ".bytes() {
        assert_eq!(b, Point::from_letter(b).to_letter());
    }
}

struct Board {
    points: Vec<Vec<Point>>,
}

impl Board {
    fn new() -> Self {
        Self { points: Vec::new() }
    }

    fn print(&self) {
        for row in &self.points {
            for &point in row {
                print!("{}", point.to_letter() as char);
            }
            println!();
        }
        println!();
    }

    fn adjacencies(&self, row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> + use<> {
        debug_assert!(row < self.len());
        debug_assert!(col < self[0].len());
        let mut ret = ArrayVec::<_, 4>::new();
        if row != 0 {
            ret.push((row - 1, col));
        }
        if row != self.len() - 1 {
            ret.push((row + 1, col));
        }
        if col != 0 {
            ret.push((row, col - 1));
        }
        if col != self[0].len() - 1 {
            ret.push((row, col + 1));
        }
        ret.into_iter()
    }

    fn infer(&mut self, row: usize, col: usize) {
        if row != 0 {
            let above = self[row - 1][col];
            self[row][col][UP].update(above[DOWN]);
        }
        if row != self.len() - 1 {
            let below = self[row + 1][col];
            self[row][col][DOWN].update(below[UP]);
        }
        if col != 0 {
            let left = self[row][col - 1];
            self[row][col][LEFT].update(left[RIGHT]);
        }
        if col != self[0].len() - 1 {
            let right = self[row][col + 1];
            self[row][col][RIGHT].update(right[LEFT]);
        }
        // At this point we've only applied updates forced on us by our neighbors, which means we
        // haven't learned anything our neighbors don't already know. Now we apply the
        // zero-or-two-edges constraint. This can discover information our neighbors don't know,
        // and if so we recurse on them.
        let mut yeses = 0;
        let mut nos = 0;
        let mut maybes = 0;
        for direction in self[row][col].iter() {
            match direction {
                Yes => yeses += 1,
                No => nos += 1,
                Maybe => maybes += 1,
            }
        }
        if maybes == 0 {
            return; // no new info
        }
        assert!(yeses <= 2);

        for adj in self.adjacencies(row, col) {
            dbg!(adj);
            self[0].clear();
        }
    }
}

impl std::ops::Deref for Board {
    type Target = Vec<Vec<Point>>;

    fn deref(&self) -> &Vec<Vec<Point>> {
        &self.points
    }
}

impl std::ops::DerefMut for Board {
    fn deref_mut(&mut self) -> &mut Vec<Vec<Point>> {
        &mut self.points
    }
}

fn main() {
    let lines: Vec<&str> = INPUT.lines().collect();
    let side = lines.len();
    let mut board = Board::new();
    // Parse the board.
    for line in &lines {
        let mut row = Vec::new();
        for &b in line.as_bytes() {
            row.push(Point::from_letter(b));
        }
        board.push(row);
    }
    board.print();
    // Mark all connections "no" along the edges.
    for i in 0..side {
        assert!(board[0][i][UP] != Yes);
        board[0][i][UP] = No;
        assert!(board[side - 1][i][DOWN] != Yes);
        board[side - 1][i][DOWN] = No;
        assert!(board[i][0][LEFT] != Yes);
        board[i][0][LEFT] = No;
        assert!(board[i][side - 1][RIGHT] != Yes);
        board[i][side - 1][RIGHT] = No;
    }
    // Infer each point at least once. Inference is recursive, so each call might solve many
    // points.
    for row in 0..side {
        for col in 0..side {
            board.infer(row, col);
        }
    }
    board.print();
}
