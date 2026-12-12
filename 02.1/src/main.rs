const INPUT: &str = include_str!("../../input_02.txt");

fn letter_to_index(letter: u8) -> u32 {
    match letter {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn distance(current: u32, next: u32) -> u32 {
    if next > current {
        next - current
    } else {
        6 - current + next
    }
}

fn main() -> anyhow::Result<()> {
    let mut current = 0;
    let mut total = 0;
    for &b in INPUT.trim().as_bytes() {
        let next = letter_to_index(b);
        total += distance(current, next);
        current = next;
    }
    dbg!(total);
    Ok(())
}
