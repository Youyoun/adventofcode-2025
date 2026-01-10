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

    let mut beams = vec![0isize; width];
    let source_pos = input.chars().position(|x| x == 'S').unwrap();
    beams[source_pos] = 1;

    let mut new_beams = vec![0isize; width];
    let mut curr_idx: usize = 0;

    input[width + 1..].chars().for_each(|c| match c {
        '^' => {
            new_beams[curr_idx - 1] += beams[curr_idx];
            new_beams[curr_idx + 1] += beams[curr_idx];
            curr_idx += 1;
        }
        '\n' => {
            curr_idx = 0;
            mem::swap(&mut beams, &mut new_beams);
            new_beams.fill(0);
        }
        _ => {
            new_beams[curr_idx] += beams[curr_idx];
            curr_idx += 1;
        }
    });

    beams.into_iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(run("Test example"), 0)
    }
}
