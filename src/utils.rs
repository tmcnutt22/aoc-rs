use std::fs;
use std::io::Error;

pub struct Instruction {
    pub dir: String, // L or R
    pub steps: i32,
}

pub fn create_instruction(s: &str) -> Instruction {
    let (dir, step) = s.split_at(1);

    Instruction {
        dir: String::from(dir),
        steps: i32::from_str_radix(step, 10).unwrap(),
    }
}

pub fn read_input(file_path: &str) -> Result<Vec<String>, Error> {
    match fs::read_to_string(file_path) {
        Ok(content) => {
            let lines: Vec<String> = content.lines().map(|line| line.to_string()).collect();
            Ok(lines)
        }
        Err(e) => Err(e),
    }
}
