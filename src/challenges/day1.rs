use std::collections::HashMap;
use std::io::Read;

pub fn run() {
    // Part 1
    println!("Running day 1 challenge!");
    let mut buf = String::new();
    std::fs::File::open("input/actual/chall_1a.txt")
        .expect("Failed to open file")
        .read_to_string(&mut buf)
        .expect("Couldn't read file!");
    let mut num_set = HashMap::new();
    for line in buf.lines() {
        if !num_set.contains_key(line) {
            num_set.insert(line, 1);
        } else {
            let val = num_set.get(line).unwrap();
            num_set.insert(line, val + 1);
        }
    }
    // println!("Unique Value and Counts: {:?}", num_set);
    //printing out top 3 values
    let mut top_values: Vec<(&str, i32)> = num_set.iter().map(|(k, v)| (*k, *v)).collect();
    top_values.sort_by(|a, b| b.1.cmp(&a.1));
    let mut bot_values = top_values.clone();
    bot_values.reverse();
    println!("Top 3 Values: {:?}", &top_values[..3]);
    //multiplying top 3 keys together
    let top_keys: Vec<i32> = top_values
        .iter()
        .take(3)
        .map(|(k, _)| k.parse::<i32>().unwrap())
        .collect();
    let product_top = top_keys.iter().product::<i32>();
    println!("Product of top 3 keys: {}", product_top);

    //part 2
    let bot_keys: Vec<i32> = bot_values
        .iter()
        .take(3)
        .map(|(k, _)| k.parse::<i32>().unwrap())
        .collect();
    let product_bot = bot_keys.iter().product::<i32>();
    println!("Product of bottom 3 keys: {}", product_bot);
}
