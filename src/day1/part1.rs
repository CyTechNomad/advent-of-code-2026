use crate::utils::input::read_input;
use std::collections::HashMap;

pub fn part1() {
    println!("This is Day1, Part 1");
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

    let mut max1 = (0u32, 0usize);
    let mut max2 = (0u32, 0usize);
    let mut max3 = (0u32, 0usize);

    for (&id, &count) in &ids {
        if count > max1.1 {
            max3 = max2;
            max2 = max1;
            max1 = (id, count);
        } else if count > max2.1 {
            max3 = max2;
            max2 = (id, count);
        } else if count > max3.1 {
            max3 = (id, count);
        }
    }

    println!("{}",max1.0*max2.0*max3.0)
}
