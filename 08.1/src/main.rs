use anyhow::Context;
use regex_lite::Regex;

const INPUT: &str = include_str!("../../input_08.txt");

fn main() -> anyhow::Result<()> {
    let re = Regex::new(
        r"Seed: (?<seed>\w+)
Password start: (?<start>\d+)
Password length: (?<length>\d+)",
    )?;
    let captures = re.captures(INPUT).context("regex match")?;
    let seed = &captures["seed"];
    let start: usize = captures["start"].parse()?;
    let length: usize = captures["length"].parse()?;
    dbg!(seed, start, length);

    let mut buf = seed.as_bytes().to_vec();
    let mut i = 0;
    while buf.len() < start + length {
        let mut copy = buf[i..][..i + 1].to_vec();
        copy.reverse();
        buf.extend_from_slice(&copy);
        i += 1;
    }
    let password = std::str::from_utf8(&buf[start - 1..][..length])?;
    dbg!(password);
    Ok(())
}
