use std::fs;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = if args.len() > 1 {
        args[1].clone()
    } else {
        String::from("input.txt")
    };

    let pieces = read_file(&path);

    //let pieces: Vec<u32> = vec![608017, 248460, 962282, 992282, 994725, 177092];

    let mut used = vec![false; pieces.len()];
    let mut curr: Vec<u32> = Vec::new();
    let mut best: Vec<u32> = Vec::new();

    for i in 0..pieces.len() {
        used[i] = true;
        curr.push(pieces[i]);
        backtraking(&pieces, &mut used, &mut curr, &mut best);
        curr.pop();
        used[i] = false;
    }

    let result = connect_pieces(&best);

    println!("{}", result);
}

fn read_file(path: &str) -> Vec<u32> {
    let text = fs::read_to_string(path).expect("could not read input.txt");
    let mut pieces: Vec<u32> = Vec::new();

    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let number: u32 = line.parse().expect("not a number");
        pieces.push(number);
    }

    pieces
}

fn connect_pieces(best: &[u32]) -> String {
    if best.is_empty() {
        return String::new();
    }
    let mut result = format!("{:06}", best[0]);
    for i in 1..best.len() {
        result.push_str(&format!("{:04}", best[i] % 10000));
    }

    result
}

fn backtraking(pieces: &Vec<u32>, used: &mut Vec<bool>, curr: &mut Vec<u32>, best: &mut Vec<u32>) {
    if curr.len() > best.len() {
        *best = curr.clone();
    }

    let last = curr[curr.len() - 1];

    for i in 0..pieces.len() {
        let next = pieces[i];
        if used[i] || last % 100 != next / 10000 {
            continue;
        }

        used[i] = true;
        curr.push(next);
        backtraking(pieces, used, curr, best);

        curr.pop();
        used[i] = false;
    }
}
