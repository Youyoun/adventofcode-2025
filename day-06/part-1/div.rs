use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn parse_line_ops(line: &str) -> Vec<char> {
    line.chars().filter(|c| *c == '+' || *c == '*').collect()
}

struct LineParserIter<'a> {
    bytes: std::str::Bytes<'a>,
}

impl<'a> LineParserIter<'a> {
    fn new(s: &'a str) -> Self {
        Self { bytes: s.bytes() }
    }
}

impl<'a> Iterator for LineParserIter<'a> {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        let mut buf: usize = 0;
        while let Some(b) = self.bytes.next() {
            if b == b' ' {
                if buf > 0 {
                    return Some(buf);
                }
            } else {
                let digit: usize = (b - b'0').try_into().unwrap();
                buf = 10 * buf + digit;
            }
        }
        if buf > 0 {
            return Some(buf);
        }
        None
    }
}

fn run(input: &str) -> isize {
    let last_line_index = input
        .strip_prefix('\n')
        .unwrap_or(input)
        .rfind('\n')
        .unwrap();
    let (ops_lines, last_line) = input.split_at(last_line_index);
    let operations = parse_line_ops(last_line);

    let mut registers: Vec<usize> = vec![0; operations.len()];
    operations
        .iter()
        .enumerate()
        .for_each(|(idx, op)| match op {
            '*' => registers[idx] = 1,
            '+' => registers[idx] = 0,
            _ => unreachable!("operation not supported"),
        });

    for line in ops_lines.split('\n') {
        for (idx, num) in LineParserIter::new(line).enumerate() {
            if operations[idx] == '+' {
                registers[idx] += num;
            } else {
                registers[idx] *= num;
            }
        }
    }
    registers.into_iter().sum::<usize>().try_into().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("Test example"), 0)
    }

    #[test]
    fn line_parser_iter_test() {
        let line = "123 456  789 ";
        let results: Vec<usize> = LineParserIter::new(line).collect();
        assert_eq!(results, vec![123, 456, 789]);
    }
}
