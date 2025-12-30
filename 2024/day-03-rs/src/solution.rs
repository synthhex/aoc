use regex::Regex;

// --- Part 1 ---
pub fn puzzle_one(input: &InputType) -> String {
    let pattern = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();
    let mut total = 0;

    for cap in pattern.captures_iter(input) {
        let a: i64 = cap[1].parse().unwrap();
        let b: i64 = cap[2].parse().unwrap();
        total += a * b;
    }

    total.to_string()
}

// --- Part 2 ---
pub fn puzzle_two(input: &InputType) -> String {
    let pattern_comb = Regex::new(r"(?P<mul>mul\((\d+),(\d+)\))|(?P<do>do\(\))|(?P<dont>don't\(\))").unwrap();

    let mut total = 0;
    let mut enabled = true;
    for cap in pattern_comb.captures_iter(input) {
        if cap.name("mul").is_some() {
            if enabled {
                let a: i64 = cap[2].parse().unwrap();
                let b: i64 = cap[3].parse().unwrap();
                total += a * b;
            }
        } else if cap.name("do").is_some() {
            enabled = true;
        } else if cap.name("dont").is_some() {
            enabled = false;
        }
    }

    total.to_string()
}

// --- Input Parsing ---
pub type InputType = String;
pub fn parse_text(content: &str) -> Option<InputType>  {
    if content.is_empty() {
        return None;
    }

    // --- SPLITTING LOGIC HERE ---

    Some(content.to_string())
}