const INPUT: &str = include_str!("../../input_03.txt");

fn main() {
    // Rows of sorted colum indexes containing trees.
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for line in INPUT.lines() {
        let mut row = Vec::new();
        for (i, &b) in line.as_bytes().iter().enumerate() {
            if b == b'#' {
                row.push(i);
            }
        }
        rows.push(row);
    }
    let mut squares_count = 0;
    for row in 0..rows.len() {
        for i in 0..rows[row].len() {
            let col = rows[row][i];
            for j in i + 1..rows[row].len() {
                let side = rows[row][j] as usize - col;
                let bottom_row = row + side;
                if bottom_row >= rows.len() {
                    // Not enough rows to fit this square.
                    break;
                }
                // Could use binary search here?
                if rows[bottom_row].contains(&col) && rows[bottom_row].contains(&(col + side)) {
                    squares_count += 1;
                }
            }
        }
    }
    dbg!(squares_count);
}
