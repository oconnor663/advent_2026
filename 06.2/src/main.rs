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
    let mut rows = vec![top_row];
    loop {
        let prev_row = rows.last().unwrap();
        let mut current_row = Vec::new();
    }
    Ok(())
}
