use std::collections::HashSet;


fn test_generation(barcode: &[u8], command: &[u8], used_colors: &[&u8]) -> bool {
    // let mut idx = 0;
    //
    // while idx < command.len() {
    //     if command[idx] == b'?' {
    //         let mut new_command = command.to_vec();
    //
    //         for used_color in used_colors {
    //             new_command[idx] = **used_color;
    //
    //             if test_generation(&barcode, &new_command, used_colors) {
    //                 return true;
    //             } else {
    //                 // println!("QM Command failed {}", String::from_utf8_lossy(&new_command));
    //             }
    //         }
    //
    //         return false;
    //     }
    //
    //     idx += 1;
    // }

    let mut new_command = command.to_vec();

    let chunks = barcode.chunks(command.len());

    for chunk in chunks {
        let mut idx = 0;

        while idx < chunk.len() {
            if chunk[idx] != new_command[idx] && chunk[idx] != b'?' {
                if new_command[idx] == b'?' {
                    new_command[idx] = chunk[idx];
                } else {
                    return false;
                }
            }

            idx += 1;
        }
    }

    println!("Found matching command {}", String::from_utf8_lossy(&new_command));

    true
}

fn calc_command_length(barcode: &[u8]) -> i32 {
    println!("Barcode: {:?}", String::from_utf8_lossy(barcode));

    // Step 1:
    // Calculate color count:
    // - It's useless to use colors that aren't part of the input, ever (unless 0 colors).
    // - Skip lower length tests than the color round.
    //
    // Step 2:
    // - Generate substring(0, colorCount) --> Test if it matches the input
    // - Generate substring(1, colorCount) --> Test, etc.
    // - ...
    // - If none matched, substring(0, colorCount + 1), then substring(1, colorCount + 1), etc.
    //
    // When encountering ?, substitute by each mandatory color, but apply same idea

    let used_colors = barcode.iter()
        .filter(|c| **c != b'?')
        .collect::<HashSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    if used_colors.len() == 0 {
        return 1;
    }

    let mut tested_length = used_colors.len();

    loop {
        for w in barcode.windows(tested_length) {
            if test_generation(barcode, w, used_colors.as_slice()) {
                return tested_length as i32;
            }
        }

        tested_length += 1;

        if tested_length > barcode.len() {
            println!("No match found");
            break;
        }
    }

    tested_length as i32
}

fn day4_part1() -> i32 {
    let input = include_str!("../data/day4/in.txt");
    let input_lines = input.lines();

    let mut sum = 0;
    for line in input_lines {
        let count = calc_command_length(line.as_bytes());
        sum += count;
    }

    sum
}

fn day4_part2() -> i32 {
    let input = include_bytes!("../data/day4/in.txt");

    let cleaned_input = input.iter().copied().filter(|c| *c != b'\n').collect::<Vec<_>>();

    println!("Cleaned input {:?}", String::from_utf8_lossy(&cleaned_input));

    calc_command_length(&cleaned_input)
}

#[test]
fn test_day4_part1() {
    assert_eq!(calc_command_length(b"rgbrgbrgbr"), 3);   // rgb
    assert_eq!(calc_command_length(b"?rv"), 2);          // vr
    assert_eq!(calc_command_length(b"o??v???y"), 5);     // ovyvo
    assert_eq!(calc_command_length(b"??bg?v??"), 4);     // bvbg
    assert_eq!(calc_command_length(b"??b?????"), 1);     // b
    assert_eq!(calc_command_length(b"???"), 1);          // r

    println!("{}", day4_part1());
}

#[test]
fn test_day4_part2() {
    println!("{}", day4_part2());
}