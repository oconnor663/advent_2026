use anyhow::Context;
use std::collections::HashMap;

const INPUT: &str = include_str!("../../input_07.txt");

#[derive(Clone, Debug)]
enum Definition {
    Coords(i32, i32),
    Diff(String, i32, i32),
    Mid(String, String),
}

fn eval(definitions: &HashMap<String, Definition>, name: &str) -> (i32, i32) {
    match &definitions[name] {
        Definition::Coords(x, y) => (*x, *y),
        Definition::Diff(name, diff_x, diff_y) => {
            let (start_x, start_y) = eval(definitions, name);
            (start_x + diff_x, start_y + diff_y)
        }
        Definition::Mid(name1, name2) => {
            let (x1, y1) = eval(definitions, name1);
            let (x2, y2) = eval(definitions, name2);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut definitions = HashMap::<String, Definition>::new();
    for line in INPUT.lines() {
        let words: Vec<_> = line.split_whitespace().collect();
        let definition = if words[2] == "at" {
            let (x, y) = words[3].split_once(",").context("split")?;
            Definition::Coords(x.parse()?, y.parse()?)
        } else if words[2] == "between" {
            assert_eq!(words[4], "and");
            Definition::Mid(words[3].to_string(), words[5].to_string())
        } else {
            assert_eq!(words[3], "from");
            let (x, y) = words[2].split_once(",").context("split")?;
            Definition::Diff(words[4].to_string(), x.parse()?, y.parse()?)
        };
        definitions.insert(words[0].to_string(), definition);
    }
    dbg!(eval(&definitions, "SHOVEL"));
    Ok(())
}
