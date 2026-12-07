use std::fs;

fn main() {
    let input: Vec<Vec<char>> = fs::read_to_string("data/input.txt")
        .expect("file not found")
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let mut count = 0;
    let w = input[1].len();
    let h = input.len();
    if w <= 0 || h <= 0 {
        println!("{w}, {h}");
        return;
    }
    for i in 1..h - 1 {
        for j in 0..w - 1 {
            let mut side = 1;
            while i + side < h && j + side < w {
                for k in 0..side{
                    if input[i][j+k] == '#'
                        && input[i + side-k][j] == '#'
                        && input[i+k][j + side] == '#'
                        && input[i + side][j + side -k] == '#'
                    {
                        count += 1;
                    }
                }
                side += 1;
            }
        }
    }
    println!("{count}");
}
