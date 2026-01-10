use std::env::args;
use std::mem;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn run(input: &str) -> isize {
    let width = input.chars().position(|x| x == '\n').unwrap();

    let mut beams = vec![false; width];
    let source_pos = input.chars().position(|x| x == 'S').unwrap();
    beams[source_pos] = true;

    let mut new_beams = vec![false; width];
    let mut curr_idx: usize = 0;
    let mut result: usize = 0;

    input[width + 1..].chars().for_each(|c| match c {
        '^' => {
            if beams[curr_idx] {
                result += 1;
            }
            new_beams[curr_idx - 1] = true;
            new_beams[curr_idx + 1] = true;
            curr_idx += 1;
        }
        '\n' => {
            curr_idx = 0;
            mem::swap(&mut beams, &mut new_beams);
            new_beams.fill(false);
        }
        _ => {
            if beams[curr_idx] {
                new_beams[curr_idx] = true;
            }
            curr_idx += 1;
        }
    });

    result as isize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("Test example"), 0)
    }
}
