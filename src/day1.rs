#[derive(Debug)]
struct Counter {
    idx: usize,
    count: usize,
}

impl Counter {
    fn new(idx: usize, count: usize) -> Self {
        Counter {
            idx,
            count,
        }
    }

    fn replace_by(&mut self, by: &Counter) {
        self.count = by.count;
        self.idx = by.idx;
    }
}

fn parse_ids() -> Vec<usize> {
    let mut ids = vec![0; 1000];

    let text = include_bytes!("../data/day1/in.txt");

    let mut current_id = 0u16;
    let mut idx = 0usize;

    while idx < text.len() {
        let c = text[idx];

        match c {
            b'0'..=b'9' => {
                current_id *= 10;
                current_id += (c - b'0') as u16;
            },
            b'\r' => {},
            b'\n' => {
                ids[current_id as usize] += 1;
                current_id = 0;
            },
            c => {
                panic!("bad input {c}");
            },
        }

        idx += 1;
    }

    ids
}

fn day1_top3() -> i32 {
    let ids = parse_ids();

    let mut top3 = (
        Counter::new(0, 0),
        Counter::new(0, 0),
        Counter::new(0, 0),
    );

    for i in 0usize..1000usize {
        let count = ids[i];

        if top3.2.count < count {
            if top3.1.count < count {
                top3.2.replace_by(&top3.1);

                if top3.0.count < count {
                    top3.1.replace_by(&top3.0);
                    top3.0.idx = i;
                    top3.0.count = count;
                } else {
                    top3.1.idx = i;
                    top3.1.count = count;
                }
            } else {
                top3.2.idx = i;
                top3.2.count = count;
            }
        }
    }

    println!("{top3:?}");

    (top3.0.idx * top3.1.idx * top3.2.idx) as i32
}

fn day1_bottom3() -> i32 {
    let ids = parse_ids();

    let mut bottom3 = (
        Counter::new(0, usize::MAX),
        Counter::new(0, usize::MAX),
        Counter::new(0, usize::MAX),
    );

    for i in 0usize..1000usize {
        let count = ids[i];

        if count == 0 {
            continue;
        }

        if bottom3.2.count > count {
            if bottom3.1.count > count {
                bottom3.2.replace_by(&bottom3.1);

                if bottom3.0.count > count {
                    bottom3.1.replace_by(&bottom3.0);
                    bottom3.0.idx = i;
                    bottom3.0.count = count;
                } else {
                    bottom3.1.idx = i;
                    bottom3.1.count = count;
                }
            } else {
                bottom3.2.idx = i;
                bottom3.2.count = count;
            }
        }
    }

    println!("{bottom3:?}");

    (bottom3.0.idx * bottom3.1.idx * bottom3.2.idx) as i32
}

#[cfg(test)]
mod tests {
    use crate::day1::day1_top3;
    use crate::day1::day1_bottom3;

    #[test]
    fn test_top3() {
        println!("{}", day1_top3());
    }

    #[test]
    fn test_bottom3() {
        println!("{}", day1_bottom3());
    }
}