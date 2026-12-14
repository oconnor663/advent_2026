use anyhow::Context;
use std::collections::{HashMap, HashSet};

const INPUT: &str = include_str!("../../input_07.txt");

#[derive(Clone, Debug)]
enum Definition {
    Coords(i32, i32),
    Diff(String, i32, i32),
    Mid(String, String),
    // Go from the first point to the second, and then the same distance again.
    Hop(String, String),
}

type Definitions = HashMap<String, Vec<Definition>>;

fn eval(definitions: &Definitions, name: &str) -> Option<(i32, i32)> {
    eval_helper(definitions, name, &mut HashSet::new(), 0)
}

fn print_indent(indent: u32) {
    for _ in 0..indent {
        print!("|   ");
    }
}

fn eval_helper(
    definitions: &Definitions,
    name: &str,
    seen: &mut HashSet<String>,
    indent: u32,
) -> Option<(i32, i32)> {
    seen.insert(name.to_string());
    let mut seen = std::mem::DropGuard::new(seen, |seen| {
        seen.remove(name);
    });
    for definition in &definitions[name] {
        print_indent(indent);
        println!("eval {name}: {definition:?}");
        return Some(match definition {
            Definition::Coords(x, y) => (*x, *y),
            Definition::Diff(from_name, diff_x, diff_y) => {
                if seen.contains(from_name) {
                    print_indent(indent);
                    println!("already seen: {from_name}");
                    continue;
                }
                let Some((start_x, start_y)) =
                    eval_helper(definitions, from_name, &mut *seen, indent + 1)
                else {
                    continue;
                };
                (start_x + diff_x, start_y + diff_y)
            }
            Definition::Mid(name1, name2) => {
                if seen.contains(name1) {
                    print_indent(indent);
                    println!("already seen: {name1}");
                    continue;
                }
                if seen.contains(name2) {
                    print_indent(indent);
                    println!("already seen: {name2}");
                    continue;
                }
                let Some((x1, y1)) = eval_helper(definitions, name1, &mut *seen, indent + 1) else {
                    continue;
                };
                let Some((x2, y2)) = eval_helper(definitions, name2, &mut *seen, indent + 1) else {
                    continue;
                };
                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
            Definition::Hop(name1, name2) => {
                if seen.contains(name1) {
                    print_indent(indent);
                    println!("already seen: {name1}");
                    continue;
                }
                if seen.contains(name2) {
                    print_indent(indent);
                    println!("already seen: {name2}");
                    continue;
                }
                let Some((x1, y1)) = eval_helper(definitions, name1, &mut *seen, indent + 1) else {
                    continue;
                };
                let Some((x2, y2)) = eval_helper(definitions, name2, &mut *seen, indent + 1) else {
                    continue;
                };
                (x1 + (x2 - x1) / 2, y1 + (y2 - y1) / 2)
            }
        });
    }
    None
}

fn main() -> anyhow::Result<()> {
    let mut definitions = Definitions::new();
    for line in INPUT.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        if words[2] == "at" {
            let (x, y) = words[3].split_once(",").context("split")?;
            definitions
                .entry(words[0].to_string())
                .or_default()
                .push(Definition::Coords(x.parse()?, y.parse()?));
        } else if words[2] == "between" {
            assert_eq!(words[4], "and");
            definitions
                .entry(words[0].to_string())
                .or_default()
                .push(Definition::Mid(words[3].to_string(), words[5].to_string()));
            definitions
                .entry(words[5].to_string())
                .or_default()
                .push(Definition::Hop(words[3].to_string(), words[0].to_string()));
            definitions
                .entry(words[3].to_string())
                .or_default()
                .push(Definition::Hop(words[5].to_string(), words[0].to_string()));
        } else {
            assert_eq!(words[3], "from");
            let (x, y) = words[2].split_once(",").context("split")?;
            let x = x.parse()?;
            let y = y.parse()?;
            definitions
                .entry(words[0].to_string())
                .or_default()
                .push(Definition::Diff(words[4].to_string(), x, y));
            definitions
                .entry(words[4].to_string())
                .or_default()
                .push(Definition::Diff(words[0].to_string(), -x, -y));
        }
    }
    dbg!(eval(&definitions, "X"));
    Ok(())
}
