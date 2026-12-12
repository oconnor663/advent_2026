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
    let mut counts = [0u32; 6];
    let mut total = 0;
    for &b in INPUT.trim().as_bytes() {
        counts[letter_to_index(b) as usize] += 1;
    }
    let mut current = 0;
    for i in [0, 5, 4, 3, 2, 1] {
        let count = counts[i as usize];
        if count == 0 {
            continue;
        }
        total += distance(current, i as u32);
        total += count.saturating_sub(1) * 6;
        current = i;
    }
    dbg!(total);
    Ok(())
}
