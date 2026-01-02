use crate::utils;

pub fn solve(input_file: &str) -> i32 {
    let lines = match utils::read_input(input_file) {
        Ok(content) => content,
        Err(e) => panic!("{e}"),
    };

    let mut sum = 50;
    let mut password = 0;

    for line in lines {
        let inst = utils::create_instruction(&line);
        let mod_steps = inst.steps % 100;

        if inst.dir == "L" {
            if sum - mod_steps < 0 {
                sum = 100 - (mod_steps - sum);
            } else {
                sum -= mod_steps;
            }
        } else {
            if sum + mod_steps > 99 {
                sum = sum + mod_steps - 100;
            } else {
                sum += mod_steps;
            }
        }

        if sum == 0 {
            password += 1;
        }
    }

    return password;
}
