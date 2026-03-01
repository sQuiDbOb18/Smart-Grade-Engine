use std::io;

// SMART GRADE ENGINE
// Read a student name and 5 test scores.
// * Validate scores (0–100)
// * Compute average and letter grade
// * Output remark (Excellent, Good, Fair, Poor, Fail)
// * Use functions for score input, average, and grade
// Hard twist: Drop the lowest score before averaging (no arrays)

// SMOKE RULE (Mandatory)
// Every project MUST:
// * Use at least 3 functions
// * Contain at least one loop
// * Contain at least one if/else chain
// * Handle wrong user input safely (no panic crashes)
// * Compile and run using cargo run

fn read_score(score_number: u8) -> f32 {
    loop {
        println!("Enter score {} (0-100)", score_number);

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read");

        match input.trim().parse::<f32>() {
            Ok(value) if value >= 0.0 && value <= 100.0 => return value,
            _ => println!("Invalid score! Please enter a number between 0 and 100."),
        }
    }
}

fn compute_average(a: f32, b: f32, c: f32, d: f32, e: f32) -> f32 {
    let mut lowest = a;

    if b < lowest {
        lowest = b
    }
    if c < lowest {
        lowest = c
    }
    if d < lowest {
        lowest = d
    }
    if e < lowest {
        lowest = e
    }

    let total = a + b + c + d + e - lowest;
    total / 4.0
}

fn letter_grade(avg: f32) -> String {
    if avg >= 90.0 {
        "A".to_string()
    } else if avg >= 75.0 {
        "B".to_string()
    } else if avg >= 60.0 {
        "C".to_string()
    } else if avg >= 40.0 {
        "D".to_string()
    } else {
        "F".to_string()
    }
}

fn remark(grade: &str) -> &'static str {
    match grade {
        "A" => "Excellent",
        "B" => "Good",
        "C" => "Fair",
        "D" => "Poor",
        _ => "Fail",
    }
}

fn read_name() -> String {
    loop {
        println!("Enter student name");
        let mut name = String::new();
        io::stdin().read_line(&mut name).expect("Failed to read");
        let name = name.trim();

        match name.trim() {
            "" => {
                println!("Name must not be an empty string");
            }
            valid_name => {
                return valid_name.to_string();
            }
        }
    }
}

fn main() {
    let name = read_name();

    let s1 = read_score(1);
    let s2 = read_score(2);
    let s3 = read_score(3);
    let s4 = read_score(4);
    let s5 = read_score(5);

    let avg = compute_average(s1, s2, s3, s4, s5);
    let grade = letter_grade(avg);
    let remark = remark(&grade);

    println!("\n----- RESULT ------");
    println!("Student name: {}", name);
    println!("Average (lowest score dropped): {:.2}", avg);
    println!("Letter Grade: {}", grade);
    println!("Remark: {}", remark);
}
