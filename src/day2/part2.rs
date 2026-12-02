use crate::utils::input::read_input;
use std::collections::HashMap;

pub fn part2() {
    println!("This is Day2, Part 2");
    let lines = read_input("src/day2/input_test.txt").expect("Could not read input file");

    for line in lines {
        match line {
            Err(e) => eprintln!("Error reading line: {}", e),
            Ok(intructions) => {
                count_steps(intructions);
            }
        }
    }
}

fn count_steps(instructions: String) {
    println!("-------------------------");
    let pattern: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut grouped_instructions: HashMap<char, isize> = HashMap::new();
    for destination in instructions.chars() {
        *grouped_instructions.entry(destination).or_insert(0) += 1;
    }

    let mut steps = 0;
    let mut last_pos: usize = 0;
    let mut current_pos: usize = 0;

    loop {
        let waypoint = pattern[current_pos];
        let count = *grouped_instructions.entry(waypoint).or_insert(0);

        let mut distance_to_next_waypoint = current_pos as isize - last_pos as isize;
        if distance_to_next_waypoint <= 0 {
            distance_to_next_waypoint += 6
        }

        println!("{}", distance_to_next_waypoint);

        steps += if count == 0 {
            0
        } else {
            distance_to_next_waypoint + ((count - 1) * 6)
        };

        println!(
            "current_pos:{}, next_waypoint:{}, count: {}, last_pos:{}, steps: {}, distance from last waypoint: {}",
            current_pos, waypoint, count, last_pos, steps, distance_to_next_waypoint
        );

        if current_pos == 1 {
            break;
        } else if current_pos == 0 {
            current_pos = 5
        } else {
            if count > 0 {
                last_pos = current_pos;
            }
            current_pos -= 1;
        }
    }
    println!("{}", steps)
}
