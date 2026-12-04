pub fn parse<'a>(input: &'a str) -> Vec<Vec<char>> {
    input.lines().map(|l| l.chars().collect()).collect()
}

pub fn solve_part_one<'a>(input: Vec<Vec<char>>) -> String {
    let mut total = 0;

    for line in input.into_iter() {
        let num = solve_line(vec![], 0, &line);
        // println!("Line: {} -> {num}", line.iter().collect::<String>());
        total += num;
    }

    total.to_string()
}

const ALTERNATIVES: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn solve_line(start: Vec<char>, index: usize, complete: &Vec<char>) -> usize {
    // Check if the pattern repeats.
    if repeats(&start, complete) {
        return start.len();
    }

    let mut start = start;

    for i in index..complete.len() {
        let next_char = complete.get(i).unwrap().clone();
        // println!("Next char: {next_char} (from {} / {})", i, index);

        if next_char == '?' {
            let mut lowest = usize::MAX;
            for alt in ALTERNATIVES.iter() {
                let mut new_start = start.clone();
                new_start.push(*alt);
                let result = solve_line(new_start.clone(), i + 1, complete);
                // println!(
                //     "\tTrying alternative: {alt} ({}) -> {result}",
                //     new_start.iter().collect::<String>()
                // );
                if result < lowest {
                    // println!("\t\tLOWEST!");
                    lowest = result;
                }
            }
            return lowest;
        }

        start.push(next_char);

        // Check if the pattern repeats.
        if repeats(&start, complete) {
            return start.len();
        }
    }

    complete.len()
}

fn repeats(pattern: &Vec<char>, complete: &Vec<char>) -> bool {
    if pattern.is_empty() {
        return false;
    }

    // println!(
    //     "Checking if pattern repeats: {} in {}",
    //     pattern.iter().collect::<String>(),
    //     complete.iter().collect::<String>()
    // );

    let mut j = 0;
    for i in 0..complete.len() {
        let pat = pattern[j];
        let c = complete[i];
        j = (j + 1) % pattern.len();
        if pat != c && c != '?' {
            // println!("FALSE");
            return false;
        }
    }
    // println!("TRUE");
    true
}

pub fn solve_part_two<'a>(input: Vec<Vec<char>>) -> String {
    let line = input.into_iter().flatten().collect::<Vec<char>>();
    solve_line(vec![], 0, &line).to_string()
}
