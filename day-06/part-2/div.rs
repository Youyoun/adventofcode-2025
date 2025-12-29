use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

enum Op {
    Addition,
    Multiplication,
}

struct Grid<'a> {
    bytes: &'a [u8],
    height: usize,
    width: usize,
}

impl<'a> Grid<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        let height = bytes.iter().filter(|&&b| b == b'\n').count() + 1;
        let width: usize = bytes.iter().position(|&b| b == b'\n').unwrap();

        Self {
            bytes: bytes,
            height: height,
            width: width,
        }
    }

    fn get(&self, row: usize, col: usize) -> u8 {
        let idx = row * (self.width + 1) + col;
        if idx >= self.bytes.len() {
            b' '
        } else {
            self.bytes[idx] as u8
        }
    }

    fn get_digit(&self, row: usize, col: usize) -> usize {
        (self.get(row, col) - b'0') as usize
    }
}

fn run(input: &str) -> isize {
    let bytes = input.strip_suffix('\n').unwrap_or(input).as_bytes();
    let grid = Grid::new(bytes);

    let mut result: usize = 0;

    let mut acc: usize = 0;
    let mut curr_op: Option<Op> = None;

    for col in 0..grid.width {
        let op_char = grid.get(grid.height - 1, col);
        if op_char == b'+' {
            result += acc;
            acc = 0;
            curr_op = Some(Op::Addition);
        } else if op_char == b'*' {
            result += acc;
            acc = 1;
            curr_op = Some(Op::Multiplication);
        }

        // read integer in this column
        let num: usize = (0..grid.height - 1).fold(0, |acc, k| {
            let b = grid.get(k, col);
            match b {
                b' ' => acc,
                b'0'..=b'9' => 10 * acc + (b - b'0') as usize,
                _ => unreachable!("unsupported character"),
            }
        });
        if num == 0 {
            continue;
        }
        match curr_op {
            Some(Op::Addition) => acc += num,
            Some(Op::Multiplication) => acc *= num,
            None => unimplemented!("invalid current op"),
        }
    }
    result += acc;
    result.try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        let grid = Grid::new("12\n34\n56\n7 ".as_bytes());
        // 3, 6, 9
        assert_eq!(grid.height, 4);
        assert_eq!(grid.width, 2);

        assert_eq!(grid.get_digit(0, 0), 1);
        assert_eq!(grid.get_digit(0, 1), 2);
        assert_eq!(grid.get_digit(1, 0), 3);
        assert_eq!(grid.get_digit(1, 1), 4);
        assert_eq!(grid.get_digit(2, 0), 5);
        assert_eq!(grid.get(3, 1), b' ');
    }
}
