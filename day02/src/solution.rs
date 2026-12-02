use std::collections::HashMap;

pub fn parse<'a>(input: &'a str) -> impl Iterator<Item = u8> + 'a {
    input.trim().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Invalid character '{c}'"),
    })
}

pub fn solve_part_one<'a>(input: impl Iterator<Item = u8>) -> String {
    let mut curr_pos = 0;
    let mut total_dist = 0;

    for n in input {
        let dist_between = (n + 6 - curr_pos) % 6;
        let dist_between = if dist_between == 0 { 6 } else { dist_between };

        total_dist += dist_between as usize;
        curr_pos = n;
    }

    total_dist.to_string()
}

pub fn solve_part_two<'a>(input: impl Iterator<Item = u8>) -> String {
    let mut num_map = HashMap::new();
    for n in input {
        *num_map.entry(n).or_insert(0) += 1;
    }

    // The optimal path should be, all red -> then all violet -> blue -> green -> yellow -> orange.
    // This is because then we would maximize our "6s" for consecutive same-color steps and also maximize the step
    // distances between different colors.
    // So 6 * NUM_RED + 5 (step to violet) + 6 * (NUM_VIOLET - 1 for the step)... etc.
    // This can be simplified into (6 * each color) - BIGGEST_STEP_BETWEEN_COLORS.

    let mut min_color = 6;
    for (&color, &count) in &num_map {
        if count == 0 {
            continue;
        }

        if color < min_color {
            min_color = color;
        }
    }
    let mut second_min_color = 6;
    for (&color, &count) in &num_map {
        if count == 0 || color <= min_color {
            continue;
        }

        if color < second_min_color {
            second_min_color = color;
        }
    }
    let max_dist = ((6 - second_min_color) + min_color) as u32;

    let color_sums = num_map.values().sum::<u32>() * 6;
    let total = color_sums - max_dist;

    total.to_string()
}
