const INPUT: &str = include_str!("../../input_04.txt");

// Check whether it's possible to reproduce `s` using a substring of length `n`.
fn check_n(s: &[u8], n: usize) -> bool {
    for i in 0..n {
        let mut b = None;
        let mut pos = i;
        while pos < s.len() {
            if s[pos] != b'?' {
                if let Some(b) = b {
                    if b != s[pos] {
                        return false;
                    }
                } else {
                    b = Some(s[pos]);
                }
            }
            pos += n;
        }
    }
    true
}

// Find the minimum `n` for which `check_n` is true.
fn min_n(s: &[u8]) -> usize {
    for n in 1.. {
        if check_n(s, n) {
            return n;
        }
    }
    unreachable!();
}

fn main() {
    let mut input = String::new();
    for line in INPUT.lines() {
        input += line;
    }
    dbg!(min_n(input.as_bytes()));
}
