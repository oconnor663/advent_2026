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
    for top_left_row in 0..rows.len() {
        for &top_left_col in &rows[top_left_row] {
            for bottom_left_row in top_left_row + 1..rows.len() {
                for &bottom_left_col in &rows[bottom_left_row] {
                    if bottom_left_col > top_left_col {
                        break;
                    }
                    let top_right_row = top_left_row + top_left_col - bottom_left_col;
                    let top_right_col = top_left_col + bottom_left_row - top_left_row;
                    let bottom_right_row = bottom_left_row + top_left_col - bottom_left_col;
                    let bottom_right_col = bottom_left_col + bottom_left_row - top_left_row;
                    if bottom_right_row >= rows.len() {
                        continue;
                    }
                    if rows[top_right_row].contains(&top_right_col)
                        && rows[bottom_right_row].contains(&bottom_right_col)
                    {
                        squares_count += 1;
                    }
                }
            }
        }
    }
    dbg!(squares_count);
}
