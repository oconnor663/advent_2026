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
use arrayvec::ArrayVec;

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

struct Board(Vec<Vec<Point>>);

impl Board {
    fn print(&self) {
        for row in &self.0 {
            for &point in row {
                print!("{}", point.to_letter() as char);
            }
            println!();
        }
        println!();
    }

    fn adjacencies(&self, row: usize, col: usize) -> impl Iterator<Item = (usize, usize)> {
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

    // fn infer(&mut self, row: usize, col: usize, )
}

impl std::ops::Deref for Board {
    type Target = Vec<Vec<Point>>;

    fn deref(&self) -> &Vec<Vec<Point>> {
        &self.0
    }
}

impl std::ops::DerefMut for Board {
    fn deref_mut(&mut self) -> &mut Vec<Vec<Point>> {
        &mut self.0
    }
}

fn main() {
    let lines: Vec<&str> = INPUT.lines().collect();
    let side = lines.len();
    let mut board = Board(Vec::new());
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
    board.print();
}
