#[allow(unused_imports)]
use std::{
    fs::File,
    io::{BufReader, stdin},
};

pub fn main() {
    let mut stdin = BufReader::new(File::open("./inputs/t257/k2").unwrap());
    // let stdin = stdin();
    // let mut stdin = stdin.lock();

    let len = read::<usize, _>(&mut stdin);
    let mut inputs = Vec::with_capacity(len);
    for _ in 0..len {
        inputs.push(read_pair::<usize, _>(&mut stdin))
    }

    for (idx, (a, b)) in inputs.into_iter().enumerate() {
        // let total: u32 = (a..=b).map(|n| phi(n).pow(2)).sum();
        // println!("Case {}: {total}", idx + 1)

        let t = phi_a_to_b(a, b);
        println!("{a}..={b}  {t:?}")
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

fn phi_1_to_n(n: usize) -> Vec<usize> {
    let mut numbers: Vec<usize> = (0..=n).collect();

    for i in 2..=n {
        if i == numbers[i] {
            for j in (1..).map(|j| j * i).take_while(|j| *j <= n) {
                numbers[j] -= numbers[j] / i
            }
        }
    }

    numbers
}

fn phi_a_to_b(a: usize, b: usize) -> Vec<usize> {
    let mut primes = Vec::new();

    let bsqrt = b.isqrt();
    let mut is_prime = vec![true; bsqrt + 1];
    is_prime[0] = false;
    is_prime[1] = false;

    for i in 2..is_prime.len() {
        if is_prime[i] {
            primes.push(i);
            for j in (i..is_prime.len()).step_by(i) {
                is_prime[j] = false;
            }
        }
    }

    let mut candi1: Vec<usize> = (a..b).collect();

    for p in &primes {
        for i in (0..candi1.len()).rev() {
            if candi1[i] % p == 0 {
                candi1.swap_remove(i);
            }
        }
    }

    candi1.sort_unstable();
    println!("candi1 = {candi1:?}");

    primes
}

fn read<T, R>(input: &mut R) -> T
where
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
    R: std::io::BufRead,
{
    let mut buf = String::new();
    input.read_line(&mut buf).unwrap();
    buf.trim().parse::<T>().unwrap()
}

fn read_pair<T, R>(input: &mut R) -> (T, T)
where
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
    R: std::io::BufRead,
{
    let mut buf = String::new();
    input.read_line(&mut buf).unwrap();
    let (a, b) = buf.trim().split_once(' ').unwrap();

    (a.parse::<T>().unwrap(), b.parse::<T>().unwrap())
}
