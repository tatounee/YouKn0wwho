#![allow(dead_code)]

/// Read one item from `input`.
fn read<T, R>(input: &mut R) -> T
where
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
    R: std::io::BufRead,
{
    let mut buf = String::new();
    input.read_line(&mut buf).unwrap();
    buf.parse::<T>().unwrap()
}

/// Read one pair of item from `input`.
/// Pair should be in the format :
/// ```text
/// <item0a> <item0b>
/// <item1a> <item1b>
/// ...
/// ```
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

/// Read one triple of item from `input`.
/// Triple should be in the format :
/// ```text
/// <item0a> <item0b> <item0c>
/// <item1a> <item1b> <item1c>
/// ...
/// ```
fn read_triple<T, R>(input: &mut R) -> (T, T, T)
where
    T: std::str::FromStr,
    <T as std::str::FromStr>::Err: std::fmt::Debug,
    R: std::io::BufRead,
{
    let mut buf = String::new();
    input.read_line(&mut buf).unwrap();
    let mut items = buf.split_whitespace();

    (
        items.next().unwrap().parse::<T>().unwrap(),
        items.next().unwrap().parse::<T>().unwrap(),
        items.next().unwrap().parse::<T>().unwrap(),
    )
}

/// Read a list of item from `input`.
/// The list should be in the format :
/// ```text
/// <length of the list>
/// <item0>
/// <item1>
/// ...
/// ```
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
