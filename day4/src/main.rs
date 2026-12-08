use std::fs;

fn main() {
    let inputs: Vec<String> = fs::read_to_string("data/input.txt")
        .expect("file not found")
        .lines()
        .map(|line| line.to_string())
        .collect::<Vec<String>>();
    let mut total = 0;
    // for line in inputs {
    //     let mut earliest = 0;
    //     let mut earliestseen = false;
    //     let mut latest = 0;
    //     let mut secondlast = 0;
    // let mut charset: Vec<char> = Vec::new();
    // let vecline: Vec<char> = line.chars().collect::<Vec<char>>();
    // for i in vecline.iter() {
    //     if charset.contains(i) {
    //         continue;
    //     }
    //     charset.push(*i);
    // }
    // let length = vecline.len();

    //     for i in 0..vecline.len() {
    //         if vecline[i] != '?' {
    //             if !earliestseen {
    //                 earliest = i;
    //                 earliestseen = true;
    //             }
    //             secondlast = latest;
    //             latest = i;
    //         }
    //     }
    //     let mut res = latest - earliest;
    //     print!("{earliest}, {latest}, {}, ", res + 1);
    //     res = std::cmp::min(res, (vecline.len() - latest) + secondlast);
    //     print!("{}\n", res + 1);
    //     count += res + 1;
    // } wow, I just needed a point in the right direction...

    for i in inputs {
        let mut success = false;
        for length in 1..=i.len() {
            let mut colors: Vec<Option<char>> = vec![None; length];
            let mut valid = true;

            for (j, e) in i.chars().enumerate() {
                if e == '?' {
                    continue;
                }
                let slot = &mut colors[j % length];
                match slot {
                    Some(thing) if *thing != e => {
                        valid = false;
                        break;
                    }
                    None => {
                        *slot = Some(e);
                    }
                    _ => {}
                }
            }
            if valid {
                success = true;
                total += length;
                break;
            }
        }
        if !success {
            total += i.len();
        }
    }
    println!("{total}");

    let single_line_input: String = fs::read_to_string("data/input.txt")
        .expect("file not found")
        .chars()
        .filter(|ch| *ch != '\n' && *ch != '\r')
        .collect();

    for length in 1..=single_line_input.len() {
        let mut colors: Vec<Option<char>> = vec![None; length];
        let mut valid = true;
        for (j, e) in single_line_input.chars().enumerate() {
            if e == '?' || e == '\n' {
                continue;
            }
            let slot = &mut colors[j % length];
            match slot {
                Some(thing) if *thing != e => {
                    valid = false;
                    break;
                }
                None => {
                    *slot = Some(e);
                }
                _ => {}
            }
        }

        if valid {
            println!("totaller: {length}");
            break;
        }
    }
}
