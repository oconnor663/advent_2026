use anyhow::Context;
use std::collections::{HashMap, HashSet};

const INPUT: &str = include_str!("../../input_06.txt");

type Neighbors = HashMap<u16, Vec<u16>>;

fn distance_map(neighbors: &Neighbors, start: u16) -> Vec<Vec<u16>> {
    let mut seen = HashSet::new();
    seen.insert(start);
    let mut points_at_distance = vec![vec![start]];
    loop {
        let mut new_points = Vec::new();
        for &point in points_at_distance.last().unwrap() {
            for &neighbor in &neighbors[&point] {
                if !seen.contains(&neighbor) {
                    seen.insert(neighbor);
                    new_points.push(neighbor);
                }
            }
        }
        if !new_points.is_empty() {
            points_at_distance.push(new_points);
        } else {
            return points_at_distance;
        }
    }
}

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
    let mut dmap0 = distance_map(&neighbors, corners[0]);
    let dmap1 = distance_map(&neighbors, corners[1]);
    for (vec0, vec1) in dmap0.iter_mut().zip(&dmap1) {
        vec0.retain(|p| vec1.contains(p));
    }
    dbg!(&dmap0[40]);
    Ok(())
}
