fn main() {
    type Num = u16;
    let file = std::fs::read_to_string(std::env::args().nth(1).expect("path to input"))
        .expect("valid file");
    let nums = file
        .lines()
        .map(|num| num.parse::<Num>().expect("valid number"));

    let mut counts = std::collections::HashMap::<Num, usize>::default();
    for num in nums {
        *counts.entry(num).or_default() += 1;
    }

    let mut heap = std::collections::BinaryHeap::<std::cmp::Reverse<(usize, Num)>>::with_capacity(
        counts.len(),
    );
    for (value, count) in counts {
        heap.push(std::cmp::Reverse((count, value)));
    }

    let mut product: u64 = 1;
    const N: usize = 3;
    for _ in 1..=N {
        product *= heap.pop().expect("at least {N} items").0.1 as u64;
    }
    println!("{product}");
}
