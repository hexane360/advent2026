use std::fs::File;
use std::io::{self, Read, Write};
use std::fmt::Display;

use super::{input_dir, verbosity};


#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

const N: usize = 6;

impl TryFrom<u8> for Color {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Color::Red),
            1 => Ok(Color::Orange),
            2 => Ok(Color::Yellow),
            3 => Ok(Color::Green),
            4 => Ok(Color::Blue),
            5 => Ok(Color::Violet),
            _ => Err(format!("Invalid color '{}'", value)),
        }
    }
}

impl TryFrom<char> for Color {
    type Error = String;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(format!("Invalid color '{}'", value)),
        }
    }
}

//roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv


fn process_part1<I, E>(iter: I, verbosity: u8) -> Result<usize, String>
where I: Iterator<Item = Result<u8, E>>,
      E: Display
{
    let mut pos: i8 = 0;
    let mut dist: usize = 0;

    let mut lock = if verbosity > 0 { Some(io::stdout().lock()) } else { None };

    for b in iter {
        let b = b.map_err(|e| format!("Error reading file: {}", e))?;
        if (b as char).is_ascii_whitespace() { continue; }

        let color = Color::try_from(b as char)? as u8 as i8;

        let signed_dist = if pos == color {
            N as i8
        } else {
            (color - pos).rem_euclid(N as i8)
        };
        dist += signed_dist.abs() as usize;
        pos = color;

        if let Some(l) = &mut lock { writeln!(l, "hop of {signed_dist:+2} to '{}'", b as char).unwrap(); }
    }

    return Ok(dist)
}

fn process_part2<I, E>(iter: I, verbosity: u8) -> Result<usize, String>
where I: Iterator<Item = Result<u8, E>>,
      E: Display
{
    let mut counts: [usize; N] = [0; N];

    let mut lock = if verbosity > 0 { Some(io::stdout().lock()) } else { None };

    for b in iter {
        let c = b.map_err(|e| format!("Error reading file: {}", e))? as char;
        if c.is_ascii_whitespace() { continue; }
        counts[Color::try_from(c)? as usize] += 1;
    }

    let mut total = 0;
    let mut pos = 0;
    loop {
        if let Some(l) = &mut lock {
            writeln!(l, "self-hops of {} on {:?}", counts[pos] * N, Color::try_from(pos as u8).unwrap()).unwrap();
        }
        total += counts[pos] * N;
        counts[pos] = 0;

        let Some((new_pos, dist)) = counts.iter().copied().enumerate().filter(|(_i, c)| *c > 0).map(|(i, _)| {
            let dist = (i as i8 - pos as i8).rem_euclid(N as i8) as usize;
            (i, dist)
        }).max_by_key(|(_i, dist)| *dist) else { break };

        if let Some(l) = &mut lock {
            writeln!(l, "hop of {} to {:?}", dist, Color::try_from(new_pos as u8).unwrap()).unwrap();
        }

        total += dist;
        counts[new_pos] -= 1;
        pos = new_pos;
    }

    Ok(total)
}

pub fn run(test: bool) -> Result<(), String> {
    let verbosity = verbosity();

    let mut input_path = input_dir().to_owned();
    input_path.push(if test { "day2_test.txt" } else { "day2.txt" });

    let file = File::open(&input_path).expect("Failed to open input file");

    let dist = process_part1(file.bytes(), verbosity)?;
    println!("Total dist: {dist}");

    let file = File::open(&input_path).expect("Failed to open input file");
    let total = process_part2(file.bytes(), verbosity)?;
    println!("Rearranged dist: {total}");

    Ok(())
}