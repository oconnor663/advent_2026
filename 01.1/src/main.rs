use std::collections::BTreeMap;

const INPUT: &str = include_str!("../../input_01.txt");

fn main() -> anyhow::Result<()> {
    let mut numbers = BTreeMap::new();
    for line in INPUT.lines() {
        let number: u32 = line.parse()?;
        *numbers.entry(number).or_insert(0) += 1;
    }
    let mut pairs: Vec<_> = numbers.iter().collect();
    pairs.sort_unstable_by_key(|(_, count)| *count);
    let mut product = 1;
    for &(&id, &count) in pairs.iter().rev().take(3) {
        dbg!(id, count);
        product *= id;
    }
    dbg!(product);
    Ok(())
}
