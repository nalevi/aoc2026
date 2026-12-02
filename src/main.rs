mod day_one;
mod day_two;

fn main() {
    println!("=== AoC 2026 ===");
    println!();

    println!("= Day one:");

    let input_one = day_one::read_ids("./src/puzzle_inputs/day_one.txt").expect("failed to read day one input");

    let day_one_part_one = day_one::solve_part_one(&input_one);
    println!("Part One: {day_one_part_one}");
    let day_one_part_two = day_one::solve_part_two(&input_one);
    println!("Part Two: {day_one_part_two}");

    println!("= Day two:");

    let input_two = day_two::read_instructions("./src/puzzle_inputs/day_two.txt").expect("Failed to read day two input");

    let day_two_part_one = day_two::solve_part_one(&input_two);
    println!("Part One: {day_two_part_one}");

    let day_two_part_two = day_two::solve_part_two(&input_two);
    println!("Part Two: {day_two_part_two}");
}
