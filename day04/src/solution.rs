pub fn parse<'a>(input: &'a str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

pub fn solve_part_one<'a>(input: Vec<Vec<char>>) -> String {
    let mut total = 0;

    for line in input.into_iter() {
        let num = solve_line(&line);
        total += num;
    }

    total.to_string()
}

fn solve_line(complete: &Vec<char>) -> usize {
    'outer: for pat_length in 1..=complete.len() {
        let mut pat = vec!['?'; pat_length];

        for (i, &c) in complete.iter().enumerate() {
            if c == '?' {
                continue;
            }

            let pat_index = i % pat_length;
            if pat[pat_index] == '?' {
                pat[pat_index] = c;
            } else if pat[pat_index] != c {
                // Missmatch found.
                continue 'outer;
            }
        }

        return pat_length;
    }

    complete.len()
}

pub fn solve_part_two<'a>(input: Vec<Vec<char>>) -> String {
    let line = input.into_iter().flatten().collect::<Vec<char>>();
    solve_line(&line).to_string()
}
