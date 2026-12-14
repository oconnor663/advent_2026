use anyhow::Context;
use std::collections::{HashMap, HashSet};

const INPUT: &str = include_str!("../../input_06.txt");

type Neighbors = HashMap<u16, Vec<u16>>;

fn main() -> anyhow::Result<()> {
    let mut neighbors = Neighbors::new();
    for line in INPUT.lines() {
        let (left, right) = line.split_once('-').context("split -")?;
        let left: u16 = left.parse()?;
        for right in right.split(',') {
            let right: u16 = right.parse()?;
            neighbors.entry(left).or_default().push(right);
            neighbors.entry(right).or_default().push(left);
        }
    }
    let corners = neighbors
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect::<Vec<u16>>();
    let top_left = corners[0]; // arbitrary, four choices
    let mut top_row = vec![top_left];
    debug_assert_eq!(neighbors[&top_left].len(), 2);
    top_row.push(neighbors[&top_left][0]); // arbitrary, two choices
    // Finish the top row.
    loop {
        let top_prev = top_row[top_row.len() - 2];
        let top_current = top_row[top_row.len() - 1];
        if neighbors[&top_current].len() == 2 {
            break;
        }
        for &neighbor in &neighbors[&top_current] {
            if neighbor == top_prev {
                continue; // the back edge
            }
            if neighbors[&neighbor].len() == 4 {
                continue; // the down edge
            }
            // the next along the top
            top_row.push(neighbor);
            break;
        }
    }
    // Extend row by row going down.
    let mut seen: HashSet<u16> = top_row.iter().copied().collect();
    let mut rows = vec![top_row];
    loop {
        let current_row = rows.last().unwrap();
        let mut next_row = Vec::new();
        for &point in current_row {
            for &neighbor in &neighbors[&point] {
                if seen.insert(neighbor) {
                    next_row.push(neighbor);
                }
            }
        }
        if next_row.is_empty() {
            break;
        }
        rows.push(next_row);
    }
    let mut coordinates = HashMap::new();
    let side = rows[0].len();
    for x in 0..side {
        for y in 0..side {
            let point = rows[rows.len() - 1 - y][x];
            coordinates.insert(point, (x, y));
        }
    }
    // XXX: Run this a bunch of times, until we see the desired arrangement come out of the
    // arbitrary choices above. I haven't implemented rotations or reflections :p
    dbg!(coordinates[&1]);
    let (want_x1, want_y1) = (47, 30);
    let xdiff = want_x1 as i32 - coordinates[&1].0 as i32;
    let ydiff = want_y1 as i32 - coordinates[&1].1 as i32;
    let mut p2 = coordinates[&2];
    p2.0 = (p2.0 as i32 + xdiff) as usize;
    p2.1 = (p2.1 as i32 + ydiff) as usize;
    dbg!(p2);
    let mut p3 = coordinates[&3];
    p3.0 = (p3.0 as i32 + xdiff) as usize;
    p3.1 = (p3.1 as i32 + ydiff) as usize;
    dbg!(p3);
    let mut p2026 = coordinates[&2026];
    p2026.0 = (p2026.0 as i32 + xdiff) as usize;
    p2026.1 = (p2026.1 as i32 + ydiff) as usize;
    dbg!(p2026);
    Ok(())
}
