#[derive(Debug)]
struct Grid {
    pub bytes: &'static [u8],
    pub width: usize,
    pub height: usize,
}

enum GridInstance {
    Example1,
    Example2,
    Input,
}

impl Grid {
    pub fn load(grid_instance: GridInstance) -> Self {
        let bytes = match grid_instance {
            GridInstance::Example1 => include_bytes!("../data/day3/example1.txt").as_slice(),
            GridInstance::Example2 => include_bytes!("../data/day3/example2.txt").as_slice(),
            GridInstance::Input => include_bytes!("../data/day3/in.txt").as_slice(),
        };

        let mut width = 0;
        while bytes[width] != b'\n' {
            width += 1;
        }

        Grid {
            bytes,
            width,
            height: (bytes.len() / (width + 1)) + 1,
        }
    }

    pub fn is_tree(self: &Self, row: usize, col: usize) -> bool {
        if col >= self.width || row >= self.height {
            false
        } else {
            let offset = col + row * (self.width + 1);
            self.bytes[offset] == b'#'
        }
    }
}



fn day3_part1(grid_instance: GridInstance) -> i32 {
    let grid = Grid::load(grid_instance);

    let mut tree_count = 0;

    for row in 0..grid.height {
        for col in 0..grid.width {
            if !grid.is_tree(row, col) {
                continue;
            }

            for candidate_col in col + 1..grid.width {
                let distance = candidate_col - col;

                if grid.is_tree(row, candidate_col) &&
                    grid.is_tree(row + distance, col) &&
                    grid.is_tree(row + distance, candidate_col) {
                    tree_count += 1;
                }
            }
        }
    }

    tree_count
}

fn day3_part2(grid_instance: GridInstance) -> i32 {
    let grid = Grid::load(grid_instance);

    let mut tree_count = 0;

    for row in 0..grid.height {
        for col in 0..grid.width {
            if !grid.is_tree(row, col) {
                continue;
            }

            for candidate_row in row..grid.height {
                let v_distance = candidate_row - row;

                for candidate_col in col + 1..grid.width {
                    let h_distance = candidate_col - col;

                    if !grid.is_tree(candidate_row, candidate_col) {
                        continue;
                    }

                    let third_col = col.checked_sub(v_distance);

                    let (third_row, third_col) = if let Some(third_col) = third_col {
                        let third_row = row + h_distance;
                        
                        if !grid.is_tree(row + h_distance, third_col) {
                            continue;
                        }

                        (third_row, third_col)
                    } else {
                        continue;
                    };

                    let fourth_row = third_row + v_distance;
                    let fourth_col = third_col + h_distance;

                    if grid.is_tree(fourth_row, fourth_col) {
                        tree_count += 1;
                    }
                }
            }
        }
    }

    tree_count
}

#[cfg(test)]
mod tests {
    use crate::day3::{day3_part1, Grid, GridInstance, day3_part2};

    #[test]
    fn test_example() {
        let grid = Grid::load(GridInstance::Example1);

        assert!(grid.is_tree(0, 0));
        assert!(grid.is_tree(0, 4));
        assert!(grid.is_tree(2, 2));
        assert!(grid.is_tree(2, 6));
        assert!(grid.is_tree(4, 0));
        assert!(grid.is_tree(4, 4));
        assert!(grid.is_tree(6, 6));
    }

    #[test]
    fn test_day3_part1_example() {
        assert_eq!(day3_part1(GridInstance::Example1), 2);
    }

    #[test]
    fn test_day3_part1() {
        println!("{}", day3_part1(GridInstance::Input));
    }

    #[test]
    fn test_day3_part2() {
        println!("{}", day3_part2(GridInstance::Input));
    }
}