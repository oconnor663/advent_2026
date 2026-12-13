use std::collections::HashSet;

const INPUT: &str = include_str!("../../input_05.txt");

fn digit(val: u32) -> &'static str {
    match val {
        0 => "0",
        1 => "1",
        2 => "2",
        3 => "3",
        4 => "4",
        5 => "5",
        6 => "6",
        7 => "7",
        8 => "8",
        9 => "9",
        _ => unreachable!(),
    }
}

#[derive(Copy, Clone, Debug)]
enum Command {
    A(u32),
    TimesA(u32),
    DivA(u32),
    AToB(u32, u32),
    Oct,
    Bksp,
}

fn apply(state: u32, command: Command) -> anyhow::Result<u32> {
    let new_state = match command {
        Command::A(a) => 10 * state + a,
        Command::TimesA(a) => state * a,
        Command::DivA(a) => state / a,
        Command::AToB(a, b) => state.to_string().replace(digit(a), digit(b)).parse()?,
        Command::Oct => format!("{state:o}").parse()?,
        Command::Bksp => {
            let s = state.to_string();
            if s.len() == 1 {
                0
            } else {
                s[..s.len() - 1].parse()?
            }
        }
    };
    Ok(if new_state <= 9999 { new_state } else { state })
}

fn main() -> anyhow::Result<()> {
    let mut commands = Vec::new();
    for word in INPUT.split_whitespace() {
        let button = &word[1..word.len() - 1];
        commands.push(if button.len() == 1 {
            Command::A(button.parse()?)
        } else if &button[..1] == "*" {
            Command::TimesA(button[1..].parse()?)
        } else if &button[..1] == "/" {
            Command::DivA(button[1..].parse()?)
        } else if &button[1..3] == "->" {
            Command::AToB(button[0..1].parse()?, button[3..4].parse()?)
        } else if button == "oct" {
            Command::Oct
        } else if button == "bksp" {
            Command::Bksp
        } else {
            unreachable!()
        });
    }
    let mut values = HashSet::new();
    values.insert(0);
    let mut prev_len = 1;
    loop {
        let mut new_values = Vec::new();
        for &value in &values {
            for &command in &commands {
                new_values.push(apply(value, command)?);
            }
        }
        values.extend(new_values);
        if values.len() == prev_len {
            break;
        }
        prev_len = values.len();
    }
    dbg!(values.iter().sum::<u32>());
    Ok(())
}
