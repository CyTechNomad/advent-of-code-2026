use crate::utils::input::read_input;

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part1() {
    println!("This is Day2, Part 1");
    let lines = read_input("src/day2/input.txt").expect("Could not read input file");

    for line in lines {
        match line {
            Err(e) => eprintln!("Error reading line: {}", e),
            Ok(intructions) => {
                follow_instructions(intructions);
            }
        }
    }
}

fn follow_instructions(instructions: String) {
    let mut steps = 0;
    let mut pos = 0;

    for destination in instructions.chars() {
        loop {
            // println!(
            //     "destination: {}, waypoint: {}, pos: {}",
            //     destination, PATTERN[pos], pos
            // );
            steps += 1;
            pos += 1;
            if steps % 6 == 0 {
                pos = 0;
            }

            if PATTERN[pos] == destination {
                break;
            }
        }
    }

    // println!("{}:{}", instructions, steps)
    println!("{}", steps);
}
