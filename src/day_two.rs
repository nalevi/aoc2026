use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;


pub fn read_instructions(file_path: &str) -> Result<String, Box<dyn Error>> {
    let file = File::open(file_path)?;
    let mut instructions = String::new();
    BufReader::new(file).read_line(&mut instructions);
    Ok(instructions)
}

pub fn solve_part_one(instructions: &str) -> i64 {
    let mut current_wp = 'r';
    let mut distance: i64 = 0;
    let waypoints = "roygbv";
    let len = waypoints.chars().count() as i64;

    for c in instructions.trim_end().chars() {
        let from = waypoints.find(current_wp).unwrap();
        let to = waypoints.find(c).unwrap();
        let mut step = (to as i64 - from as i64).rem_euclid(len);
        if step == 0 {
            step = len; // same waypoint: wrap a full lap forward
        }
        distance += step;
        current_wp = c;
    }

    distance
}

pub fn solve_part_two(instructions: &str) -> i64 {
    let mut rearranged_instructions = String::new();
    let waypoints = "roygbv";
    // Start with reds, as it is fixed we start from there, even if there is 0 we can move on from here
    let mut n = instructions.matches('r').count();
    rearranged_instructions.extend(std::iter::repeat_n('r', n));

    for ch in waypoints.chars().rev() {
        println!("Current char: {ch}");
        if ch == 'r' {
            break;
        }
        n = instructions.matches(ch).count();
        if n > 0 {
            rearranged_instructions.extend(std::iter::repeat_n(ch, n));
        }
    }

    println!("Rearranged: {rearranged_instructions}");


    solve_part_one(&rearranged_instructions)
}