#[allow(unused_imports)]
use std::{
    fs::File,
    io::{BufReader, stdin},
};

pub fn main() {
    // let mut stdin = BufReader::new(File::open("./inputs/t257/k1").unwrap());
    let stdin = stdin();
    let mut stdin = stdin.lock();

    let input = read::<u32, _>(&mut stdin);
    println!("input = {input}");
}
