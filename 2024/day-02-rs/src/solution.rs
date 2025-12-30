// --- Part 1 ---
pub fn puzzle_one(input: &InputType) -> String {
    let mut safe = 0;

    for report in input {
        let mut prev = report[0];
        let inc = report[1] > prev;
        safe += 'rep: {
            for &entry in report[1..].iter() {
                let not_increasing = inc && entry < prev;
                let not_decreasing = !inc && entry > prev;
                
                if not_increasing || not_decreasing {
                    break 'rep 0;
                }

                let diff = (entry - prev).abs();
                if diff > 3 || diff < 1 {
                    break 'rep 0;
                }
                prev = entry;
            }
            1
        };
    }

    safe.to_string()
}

// --- Part 2 ---
pub fn puzzle_two(input: &InputType) -> String {
    let mut safe = 0;

    let is_safe = |level: &Vec<i64>| {
        let inc = level.windows(2).all(|w| w[1] > w[0] && w[1] - w[0] <= 3);
        let dec = level.windows(2).all(|w| w[1] < w[0] && w[0] - w[1] <= 3);
        inc || dec
    };

    for level in input {
        let is_valid = is_safe(level);

        if !is_valid {
            let fixable = (0..level.len()).any(|i| {
                let mut dampened = level.clone();
                dampened.remove(i);
                is_safe(&dampened)
            });

            if fixable {
                safe += 1;
            }
        } else {
            safe += 1;
        }
    }

    safe.to_string()
}

// --- Input Parsing ---
pub type InputType = Vec<Vec<i64>>;
pub fn parse_text(content: &str) -> Option<InputType>  {
    if content.is_empty() {
        return None;
    }

    // --- SPLITTING LOGIC HERE ---
    let reports = content
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|s| s.parse::<i64>().expect("Parse error."))
                .collect()
        })
        .collect();
    
    Some(reports)
}