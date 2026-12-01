use std::collections::HashMap;

pub fn parse<'a>(input: &'a str) -> impl Iterator<Item = u32> + 'a {
    input
        .lines()
        .into_iter()
        .map(|l| l.parse::<u32>().expect("Valid u32"))
}

pub fn solve_part_one<'a>(input: impl Iterator<Item = u32>) -> String {
    let mut nums = HashMap::new();
    for num in input {
        *nums.entry(num).or_insert(0usize) += 1;
    }

    let mut nums = nums.into_iter().collect::<Vec<_>>();
    nums.sort_by(|(_, a), (_, b)| a.cmp(b));

    let (first, _) = nums.pop().unwrap();
    let (second, _) = nums.pop().unwrap();
    let (third, _) = nums.pop().unwrap();

    (first * second * third).to_string()
}

pub fn solve_part_two<'a>(input: impl Iterator<Item = u32>) -> String {
    let mut nums = HashMap::new();
    for num in input {
        *nums.entry(num).or_insert(0usize) += 1;
    }

    let mut nums = nums.into_iter().collect::<Vec<_>>();
    nums.sort_by(|(_, a), (_, b)| b.cmp(a));

    let (first, _) = nums.pop().unwrap();
    let (second, _) = nums.pop().unwrap();
    let (third, _) = nums.pop().unwrap();

    (first * second * third).to_string()
}
