use std::collections::HashMap;
use std::fs;

fn main() {
    let mut hash: HashMap<u16, u16> = HashMap::new();
    let filepath = "data/input.txt";
    let data = fs::read_to_string(filepath).expect("Failed to open file");
    for num in data.split_whitespace() {
        let temp: u16 = num
            .parse::<u16>()
            .expect("Incorrect format for parsing to u16");

        hash.entry(temp)
            .and_modify(|temp| *temp += 1)
            .or_insert(1_u16);
    }

    let mut biggest: Vec<u16> = vec![0, 0, 0];
    let mut smallest: Vec<u16> = vec![0, 0, 0];
    for (k, v) in hash.iter() {
        if biggest.contains(&0) {
            for (i, big) in biggest.iter().enumerate() {
                if *big == 0 {
                    biggest[i] = *k;
                    break;
                }
            }
            continue;
        }

        if smallest.contains(&0) {
            for (i, small) in smallest.iter().enumerate() {
                if *small == 0 {
                    smallest[i] = *k;
                    break;
                }
            }
            continue;
        }
        if v > hash.get(&biggest[2]).expect("real value") {
            biggest[0] = biggest[1];
            biggest[1] = biggest[2];
            biggest[2] = *k;
        } else if v > hash.get(&biggest[1]).expect("real value") {
            biggest[0] = biggest[1];
            biggest[1] = *k;
        } else if v > hash.get(&biggest[0]).expect("real value") {
            biggest[0] = *k;
        }

        if v < hash.get(&smallest[2]).expect("real value") {
            smallest[0] = smallest[1];
            smallest[1] = smallest[2];
            smallest[2] = *k;
        } else if v < hash.get(&smallest[1]).expect("real value") {
            smallest[0] = smallest[1];
            smallest[1] = *k;
        } else if v < hash.get(&smallest[0]).expect("real value") {
            smallest[0] = *k;
        }
    }
    println!("{:?}", biggest);
    println!(
        "{}",
        biggest[0] as u64 * biggest[1] as u64 * biggest[2] as u64
    );

    println!("{:?}", smallest);
    println!(
        "{}",
        smallest[0] as u64 * smallest[1] as u64 * smallest[2] as u64
    );
}
