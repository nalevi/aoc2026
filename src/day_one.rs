use std::cmp::Reverse;
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

pub fn read_ids(file_name: &str) -> Result<Box<[i32]>, Box<dyn Error>> {
    let file = File::open(file_name)?;
    let mut ids = Vec::new();
    for line in BufReader::new(file).lines() {
        ids.push(line?.trim().parse::<i32>()?);
    }
    Ok(ids.into_boxed_slice())
}

fn count_ids(ids: &[i32]) -> Vec<(i32, usize)> {
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut sorted: Vec<(i32, usize)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(id, count)| (Reverse(count), id)); // count descending, id ascending as tiebreaker
    sorted
}

pub fn solve_part_one(input_arr: &[i32]) -> usize {
    let id_counts = count_ids(input_arr);

    (id_counts[0].0 as usize) * (id_counts[1].0 as usize) * (id_counts[2].0 as usize)
}

pub fn solve_part_two(input_arr: &[i32]) -> usize {
    let id_counts = count_ids(input_arr);

    (id_counts[id_counts.len()-1].0 as usize) * (id_counts[id_counts.len()-2].0 as usize) * (id_counts[id_counts.len()-3].0 as usize)
}
