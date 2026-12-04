use std::collections::HashMap;
use std::fs;

fn main() {
    let mut colors: HashMap<char, i32> = HashMap::new();
    colors.entry('r').or_insert(0);
    colors.entry('o').or_insert(1);
    colors.entry('y').or_insert(2);
    colors.entry('g').or_insert(3);
    colors.entry('b').or_insert(4);
    colors.entry('v').or_insert(5);

    let mut cur: i32 = 0;
    let mut total_distance: i32 = 0;
    let instructions: Vec<char> = fs::read_to_string("data/input.txt")
        .expect("file doesn't exist")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let total = instructions.len();
    let max_dist = 6 * total - 5;
    for color in instructions.into_iter() {
        let index: i32 = *colors.get(&color).unwrap_or_else(|| panic!("{color:?}"));
        let distance: i32 = (index - cur).rem_euclid(6);
        total_distance += distance;
        if distance == 0 {
            total_distance += 6;
        }
        cur = index;
    }
    println!("{total_distance}");

    println!("(Max distance: {max_dist})");
}
