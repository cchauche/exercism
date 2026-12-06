pub fn square(s: u32) -> u64 {
    if !(1..=64).contains(&s) {
        panic!("No square {}", s)
    };

    2_u64.pow(s - 1)
}

pub fn total() -> u64 {
    let mut sum: u64 = 0;

    for i in 1..=64 {
        sum += square(i)
    }

    sum
}
