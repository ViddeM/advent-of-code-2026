pub fn parse<'a>(input: &'a str) -> Map {
    let vs = input
        .lines()
        .map(|row| {
            row.chars()
                .map(|c| match c {
                    '.' => false,
                    '#' => true,
                    _ => panic!("Unexpected character"),
                })
                .collect::<Vec<bool>>()
        })
        .collect::<Vec<_>>();

    let height = vs.len();
    let width = if height > 0 { vs[0].len() } else { 0 };

    Map {
        vals: vs,
        width,
        height,
    }
}

pub fn solve_part_one<'a>(input: Map) -> String {
    let mut count = 0;

    // For each tree, check for and count each square to the right / below it.
    for y in 0..input.height {
        for x in 0..input.width {
            let top_left = input.get_at(x, y);

            if top_left {
                for x2 in (x + 1)..input.width {
                    let top_right = input.get_at(x2, y);
                    if top_right {
                        let diff = x2 - x;
                        if y + diff < input.height
                            && input.get_at(x, y + diff)
                            && input.get_at(x2, y + diff)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count.to_string()
}

pub fn solve_part_two<'a>(input: Map) -> String {
    let mut count = 0;

    for y in 0..input.height {
        for x in 0..input.width {
            let top_left = input.get_at(x, y);

            // check for all X points to the right and below the current top-left point.
            if top_left {
                for y2 in y..input.height {
                    for x2 in (x + 1)..input.width {
                        let top_right = input.get_at(x2, y2);
                        if top_right {
                            let diff_x = x2 - x;
                            let diff_y = y2 - y;

                            // We now have two points, (x, y) and (x2, y2)
                            // These are "the top" of our square, these form either a line or a triangle with sides diff_x and diff_y.
                            // To find the bottom-left point (x3, y3), we need to invert this triangle and add it to the top-left point.
                            // To find the bottom-right point (x4, y4), we need to add the non-inverted triangle to the bottom-left point.

                            if diff_y > x || y + diff_x >= input.height {
                                // The bottom_left point (x3, y3) would be outside the map
                                continue;
                            }

                            let x3 = x - diff_y;
                            let y3 = y + diff_x;
                            let bottom_left = input.get_at(x3, y3);
                            if !bottom_left {
                                continue;
                            }

                            if y3 + diff_y >= input.height {
                                // The bottom_right point (x4, y4) would be outside the map
                                continue;
                            }

                            let x4 = x3 + diff_x;
                            let y4 = y3 + diff_y;
                            let bottom_right = input.get_at(x4, y4);
                            if !bottom_right {
                                continue;
                            }

                            count += 1;
                        }
                    }
                }
            }
        }
    }

    count.to_string()
}

pub struct Map {
    vals: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

impl Map {
    pub fn get_at(&self, x: usize, y: usize) -> bool {
        if x >= self.width {
            panic!("X coordinate out of bounds");
        }
        if y >= self.height {
            panic!("Y coordinate out of bounds");
        }
        *self
            .vals
            .get(y)
            .and_then(|row| row.get(x))
            .expect("Cell within bounds to exist")
    }
}
