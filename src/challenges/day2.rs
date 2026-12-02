use std::collections::HashMap;
use std::io::Read;

pub fn run() {
    let mut buf = String::new();
    std::fs::File::open("input/actual/chall_2a.txt")
        .expect("Failed to open file")
        .read_to_string(&mut buf)
        .expect("Couldn't read file!");
    buf = buf.trim().to_owned();
    println! {"{}",get_distance(buf.clone())};
    let mut h: HashMap<char, usize> =
        HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);
    buf.chars().for_each(|c| {
        h.insert(c, h.get(&c).unwrap() + 1);
    });
    // Order: r -> v -> b -> g -> y -> o
    let mut funny_string: Vec<char> = Vec::new();
    funny_string.append(&mut "r".repeat(*h.get(&'r').unwrap()).chars().collect());
    funny_string.append(&mut "v".repeat(*h.get(&'v').unwrap()).chars().collect());
    funny_string.append(&mut "b".repeat(*h.get(&'b').unwrap()).chars().collect());
    funny_string.append(&mut "g".repeat(*h.get(&'g').unwrap()).chars().collect());
    funny_string.append(&mut "y".repeat(*h.get(&'y').unwrap()).chars().collect());
    funny_string.append(&mut "o".repeat(*h.get(&'o').unwrap()).chars().collect());
    let funny_result = String::from_iter(funny_string.iter());
    println!("{}", get_distance(funny_result));
}

fn get_distance(program: String) -> i32 {
    let mut total_distance = 0;
    let mut place = 1;
    for c in program.chars() {
        let next_step = match c {
            'r' => 1,
            'o' => 2,
            'y' => 3,
            'g' => 4,
            'b' => 5,
            'v' => 6,
            _ => panic!("huh!"),
        };
        if next_step == place {
            total_distance += 6;
        } else if next_step < place {
            let step = (next_step + 6) - place;
            total_distance += step;
        } else {
            let step = next_step - place;
            total_distance += step;
        }
        place = next_step;
    }
    total_distance
}
