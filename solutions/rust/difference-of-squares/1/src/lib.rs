pub fn square_of_sum(n: u32) -> u32 {
    let mut sum: u32 = 0;
    for i in 1..=n {
        // println!("i is: {i:?}");
        sum = sum + i
    };
    sum.pow(2)
}

pub fn sum_of_squares(n: u32) -> u32 {
    let mut sum: u32 = 0;
    for i in 1..=n {
        sum += i.pow(2)
    };
    sum
}

pub fn difference(n: u32) -> i64 {
    i64::from(square_of_sum(n)) - i64::from(sum_of_squares(n))
}
