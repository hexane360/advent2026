use std::{collections::HashMap, fmt::Display, fs::File, io::{self, BufRead, BufReader, Write}};

use super::{input_dir, verbosity};

fn process_lines<I, E>(map: &mut HashMap<u64, usize>, lines: I) -> Result<(), String>
where I: IntoIterator<Item = Result<String, E>>,
      E: Display
{
    lines.into_iter().try_for_each(|line| {
        *map.entry(
            line.map_err(|e| format!("Error reading file: {}", e))?
                .parse::<u64>().map_err(|e| format!("Error parsing file: {}", e))?
        ).or_default() += 1;
        Ok(())
    })
}

pub fn run(test: bool) -> Result<(), String> {
    let verbosity = verbosity();

    let mut input_path = input_dir().to_owned();
    input_path.push(if test { "day1_test.txt" } else { "day1.txt" });

    println!("input_path: {:?}", input_path);
    let file = File::open(input_path).expect("Failed to open input file");
    let mut map = HashMap::new();
    process_lines(&mut map, BufReader::new(file).lines())?;

    let mut entries: Vec<_> = map.drain().collect();

    entries.sort_by_key(|t| usize::MAX - t.1);

    if verbosity > 0 {
        let mut lock = io::stdout().lock();
        writeln!(lock, "Counts: ").unwrap();
        for (k, v) in entries.iter() {
            writeln!(lock, "{k:5} {v:5}").unwrap();
        }
    }

    let prod: u64 = [0, 1, 2].into_iter().map(|i| entries[i].0).product();
    println!("Most common: {prod}");
    let prod: u64 = [0, 1, 2].into_iter().map(|i| entries[entries.len() - i - 1].0).product();
    println!("Least common: {prod}");

    Ok(())
}