use itertools::Itertools;
use tap::Pipe;

fn main() {
    let (p1, p2) = day1();
    println!("Day 1.1: {p1}\nDay 1.2: {p2}");
}

fn day1() -> (i32, i32) {
    include_str!("./i1.txt")
        .lines()
        .flat_map(str::parse::<i32>)
        .counts()
        .pipe(|c| {
            (
                c.iter()
                    .k_largest_by_key(3, |&(_, v)| v)
                    .map(|(k, _)| k)
                    .product(),
                c.iter()
                    .k_smallest_by_key(3, |&(_, v)| v)
                    .map(|(k, _)| k)
                    .product(),
            )
        })
}
