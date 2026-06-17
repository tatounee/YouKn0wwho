#![allow(dead_code)]
#[allow(unused_imports)]
use std::{
    fs::File,
    io::{BufReader, stdin},
};

pub fn main() {
    // let mut stdin = BufReader::new(File::open("./inputs/t257/k1").unwrap());
    let stdin = stdin();
    let mut stdin = stdin.lock();

    let inputs = read_list::<u32, _>(&mut stdin);

    for n in inputs {
        println!("{}", phi(n))
    }
}

fn phi(mut n: u32) -> u32 {
    let mut out = n;
    let n_ = n;
    for i in 2..n_ {
        if i * i > n {
            break;
        }

        if n % i == 0 {
            while n % i == 0 {
                n /= i;
            }
            out -= out / i;
        }
    }
    if n > 1 {
        out -= out / n;
    }

    out
}

fn read_list<T, R>(input: &mut R) -> Vec<T>
where
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
    R: std::io::BufRead,
{
    let mut buf = String::new();
    input.read_line(&mut buf).unwrap();

    let len = buf.trim().parse().unwrap();

    let mut inputs = Vec::with_capacity(len);

    for _ in 0..len {
        buf.clear();
        input.read_line(&mut buf).unwrap();
        inputs.push(buf.trim().parse::<T>().unwrap())
    }

    inputs
}
