use std::fs;
use std::time::Instant;

mod solution;

fn run_solution(label: &str, part_two: bool, input: &Option<solution::InputType>) -> () {
    let full_label = format!("[{label}]");
    
    let Some(some_input) = input else {
        println!("{full_label:<9} :   No input (-None-)");
        return;
    };

    let now = Instant::now();
    let res = if part_two { solution::puzzle_two(some_input) } else { solution::puzzle_one(some_input) };
    let elapsed = now.elapsed().as_secs_f64();

    println!("{full_label:<9} : {res:>10} ({elapsed:.3}s)")
}

fn main() {
    let raw_input = fs::read_to_string("input.txt").expect("Input file error.");
    let raw_example = fs::read_to_string("example.txt").expect("Example file error.");
    let raw_manual = fs::read_to_string("manual.txt").expect("Manual file error.");

    let parsed_input = solution::parse_text(raw_input.trim_end());
    let parsed_example = solution::parse_text(raw_example.trim_end());
    let parsed_manual= solution::parse_text(raw_manual.trim_end());

    println!("--- PART 1 ---");
    run_solution("Input", false, &parsed_input);
    run_solution("Example", false, &parsed_example);
    run_solution("Manual", false, &parsed_manual);

    println!("--- PART 2 ---");
    run_solution("Input", true, &parsed_input);
    run_solution("Example", true, &parsed_example);
    run_solution("Manual", true, &parsed_manual);
}