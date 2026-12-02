const INPUT: &[u8] = include_bytes!("../data/day2/in.txt");

fn pos_to_int(c: u8) -> i32 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!(),
    }
}

fn calc_distance(a: i32, b: i32) -> i32 {
    let mut added_distance = b - a;

    if added_distance < 0 {
        added_distance += 6;
    }

    added_distance
}

fn day2_part1() -> i32 {
    let mut total_distance = 0;
    let mut current_position = 0;

    for c in INPUT {
        let new_position = pos_to_int(*c);
        total_distance += calc_distance(current_position, new_position);
        current_position = new_position;
    }

    total_distance
}

fn day2_part2() -> i32 {
    let mut r_count = 0;
    let mut o_count = 0;
    let mut y_count = 0;
    let mut g_count = 0;
    let mut b_count = 0;
    let mut v_count = 0;

    for c in INPUT {
        match c {
            b'r' => r_count += 1,
            b'o' => o_count += 1,
            b'y' => y_count += 1,
            b'g' => g_count += 1,
            b'b' => b_count += 1,
            b'v' => v_count += 1,
            _ => unreachable!(),
        }
    }

    let mut max_distance = r_count * 6;

    let mut current_position = 0;

    if v_count > 0 {
        let new_position = pos_to_int(b'v');
        max_distance += calc_distance(current_position, new_position);
        max_distance += 6 * (v_count - 1);
        current_position = new_position;
    }

    if b_count > 0 {
        let new_position = pos_to_int(b'b');
        max_distance += calc_distance(current_position, new_position);
        max_distance += 6 * (b_count - 1);
        current_position = new_position;
    }

    if g_count > 0 {
        let new_position = pos_to_int(b'g');
        max_distance += calc_distance(current_position, new_position);
        max_distance += 6 * (g_count - 1);
        current_position = new_position;
    }

    if y_count > 0 {
        let new_position = pos_to_int(b'y');
        max_distance += calc_distance(current_position, new_position);
        max_distance += 6 * (y_count - 1);
        current_position = new_position;
    }

    if o_count > 0 {
        let new_position = pos_to_int(b'o');
        max_distance += calc_distance(current_position, new_position);
        max_distance += 6 * (o_count - 1);
    }

    max_distance
}

#[cfg(test)]
mod tests {
    use crate::day2::day2_part1;
    use crate::day2::day2_part2;

    #[test]
    fn test_day2_part1() {
        println!("{}", day2_part1());
    }

    #[test]
    fn test_day2_part2() {
        println!("{}", day2_part2());
    }
}
