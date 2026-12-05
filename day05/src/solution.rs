use std::collections::HashSet;

pub fn parse<'a>(input: &'a str) -> Vec<Ins> {
    input
        .trim()
        .split(" ")
        .map(|t| {
            let op = t
                .strip_prefix("[")
                .expect("Failed to strip [")
                .strip_suffix("]")
                .expect("Failed to strip ]");

            Ins::parse(op)
        })
        .collect()
}

pub fn solve_part_one<'a>(input: Vec<Ins>) -> String {
    let mut number: HashSet<u32> = HashSet::new();

    for ins in input.iter() {
        let n = handle_button_presses(vec![ins]);
        number.insert(n);
        for ins2 in input.iter() {
            let n = handle_button_presses(vec![ins, ins2]);
            number.insert(n);
            for ins3 in input.iter() {
                let n = handle_button_presses(vec![ins, ins2, ins3]);
                number.insert(n);
            }
        }
    }

    number.into_iter().sum::<u32>().to_string()
}

pub fn solve_part_two<'a>(input: Vec<Ins>) -> String {
    let mut visited = HashSet::new();
    let mut queue = vec![0u32];

    while let Some(num) = queue.pop() {
        if visited.contains(&num) {
            continue;
        }
        visited.insert(num);

        let val = Value::from_u32(num);
        for inp in input.iter() {
            let mut v2 = val.clone();
            handle_button_press(&mut v2, inp);
            if v2.num() != val.num() {
                queue.push(v2.num());
            }
        }
    }

    visited.into_iter().sum::<u32>().to_string()
}

#[derive(Debug)]
pub enum Ins {
    Num(char),
    Mul(char),
    Div(char),
    Replace { a: char, b: char },
    Oct,
    Backspace,
}

impl Ins {
    fn parse(s: &str) -> Self {
        if s.eq("bksp") {
            return Self::Backspace;
        }

        if s.eq("oct") {
            return Self::Oct;
        }

        if let Some((a, b)) = s.split_once("->") {
            return Self::Replace {
                a: a.chars()
                    .next()
                    .expect("replace from to have at least one char"),
                b: b.chars()
                    .next()
                    .expect("replace to to have at least one char"),
            };
        }

        if let Some(n) = s.strip_prefix("/") {
            return Self::Div(
                n.chars()
                    .next()
                    .expect("replace to to have at least one char"),
            );
        }

        if let Some(n) = s.strip_prefix("*") {
            return Self::Mul(
                n.chars()
                    .next()
                    .expect("replace to to have at least one char"),
            );
        }

        Self::Num(
            s.chars()
                .next()
                .expect("replace to to have at least one char"),
        )
    }
}

#[derive(Debug, Clone)]
struct Value {
    chars: Vec<char>,
}

impl Value {
    fn new() -> Self {
        Self { chars: vec!['0'] }
    }

    fn from_u32(num: u32) -> Self {
        Self {
            chars: num.to_string().chars().collect(),
        }
    }

    fn num(&self) -> u32 {
        let s = self.chars.iter().collect::<String>();
        s.parse::<u32>().expect("Failed to parse num")
    }

    fn set_chars(&mut self, chars: Vec<char>) {
        if chars.len() <= 4 {
            self.chars = chars;
        }
    }

    fn mul(&mut self, c: char) {
        let num = c.to_digit(10).expect("Number");
        let new_num = self.num() * num;

        self.set_chars(new_num.to_string().chars().collect());
    }

    fn div(&mut self, c: char) {
        let num = c.to_digit(10).expect("Number");
        let new_num = self.num() / num;
        self.set_chars(new_num.to_string().chars().collect());
    }

    fn replace(&mut self, from: char, to: char) {
        let new_chars = self
            .chars
            .iter()
            .map(|&c| if c == from { to } else { c })
            .collect();

        self.set_chars(new_chars);
    }

    fn to_oct(&mut self) {
        let new_num = format!("{:o}", self.num());
        self.set_chars(new_num.chars().collect());
    }

    fn backspace(&mut self) {
        self.chars.pop();
        if self.chars.is_empty() {
            self.chars.push('0')
        }
    }

    fn append(&mut self, num: char) {
        if self.num() == 0 {
            self.chars = vec![num];
        } else if self.chars.len() < 4 {
            self.chars.push(num);
        }
    }
}

fn handle_button_presses(buttons: Vec<&Ins>) -> u32 {
    let mut val = Value::new();

    for button in buttons.into_iter() {
        handle_button_press(&mut val, button)
    }

    val.num()
}

fn handle_button_press(val: &mut Value, ins: &Ins) {
    match *ins {
        Ins::Num(n) => {
            val.append(n);
        }
        Ins::Mul(n) => val.mul(n),
        Ins::Div(n) => val.div(n),
        Ins::Replace { a, b } => val.replace(a, b),
        Ins::Oct => val.to_oct(),
        Ins::Backspace => val.backspace(),
    }
}
