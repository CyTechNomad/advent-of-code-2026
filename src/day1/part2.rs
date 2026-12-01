use crate::utils::input::read_input;
use std::collections::HashMap;

pub fn part2() {
    println!("This is Day1, Part 2");
    let lines = read_input("src/day1/input.txt").expect("Could not read input file");

    let mut ids: HashMap<u32, usize> = HashMap::new();

    for line in lines {
        match line {
            Err(e) => eprintln!("Error reading line: {}", e),
            Ok(content) => match content.trim().parse::<u32>(){
                Ok (id) => {
                    *ids.entry(id).or_insert(0) +=1;
                }
                Err(e) => eprintln!("Invalid uint '{}': {}", content, e)
            }
        }
    }

    let mut min1 = (0u32, usize::MAX);
    let mut min2 = (0u32, usize::MAX);
    let mut min3 = (0u32, usize::MAX);

    for (&id, &count) in &ids {
        if count < min1.1 {
            min3 = min2;
            min2 = min1;
            min1 = (id, count);
        } else if count < min2.1 {
            min3 = min2;
            min2 = (id, count);
        } else if count < min3.1 {
            min3 = (id, count);
        }
    }

    println!("{}",min1.0*min2.0*min3.0)
}
