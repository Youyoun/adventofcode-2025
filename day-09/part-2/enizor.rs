use std::env::args;
use std::time::Instant;

use aoc::enizor::parser::Parser;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

fn is_inside_point(x: usize, y: usize, vertical_vertices: &[Vertex]) -> bool {
    match vertical_vertices.binary_search(&Vertex {
        pos: x,
        start: 0,
        end: 0,
        up: false,
    }) {
        Ok(_) => panic!("there should be no empty vertex in input"),
        Err(mut i) => {
            let mut count = 0isize;
            while i < vertical_vertices.len() {
                let v = &vertical_vertices[i];
                if v.start <= y && y <= v.end {
                    if v.pos == x {
                        count = 1;
                        break;
                    } else {
                        count += if v.up { 1 } else { -1 };
                    }
                }
                i += 1;
            }
            count != 0
        }
    }
}

fn valid_rec(
    p1: (usize, usize),
    p2: (usize, usize),
    vertical_vertices: &[Vertex],
    horizontal_vertices: &[Vertex],
) -> bool {
    if !is_inside_point(p1.0, p1.1, vertical_vertices) {
        return false;
    }
    match vertical_vertices.binary_search(&Vertex {
        pos: p1.0,
        start: 0,
        end: 0,
        up: false,
    }) {
        Ok(_) => panic!("there should be no empty vertex in input"),
        Err(mut i) => {
            while i < vertical_vertices.len() {
                let v = &vertical_vertices[i];
                if v.pos > p2.0 {
                    break;
                }
                if !(v.start > p2.1 || v.end < p1.1) {
                    return false;
                }
                i += 1;
            }
        }
    }
    match horizontal_vertices.binary_search(&Vertex {
        pos: p1.1,
        start: 0,
        end: 0,
        up: false,
    }) {
        Ok(_) => panic!("there should be no empty vertex in input"),
        Err(mut i) => {
            while i < horizontal_vertices.len() {
                let v = &horizontal_vertices[i];
                if v.pos > p2.1 {
                    break;
                }
                if !(v.start > p2.0 || v.end < p1.0) {
                    return false;
                }
                i += 1;
            }
        }
    }
    true
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, PartialOrd, Ord)]
struct Vertex {
    pos: usize,
    start: usize,
    end: usize,
    up: bool,
}

fn run(input: &str) -> usize {
    let mut parser = Parser::from_input(&input);
    let mut points = vec![];
    let mut vertical_vertices = vec![];
    let mut horizontal_vertices = vec![];
    while let Some(x) = parser.parse_usize() {
        parser.cur += 1;
        let y = parser
            .parse_usize()
            .unwrap_or_else(|| panic!("failed to parse near {}", parser.cur));
        parser.cur += 1;
        points.push((x, y));
    }
    let mut i = 1;
    let mut prev = points[0];
    while i < points.len() {
        let p = points[i];
        if p.0 == prev.0 && p.1 != prev.1 {
            vertical_vertices.push(Vertex {
                pos: prev.0,
                start: prev.1.min(p.1),
                end: prev.1.max(p.1),
                up: prev.1 < p.1,
            });
        } else {
            horizontal_vertices.push(Vertex {
                pos: prev.1,
                start: prev.0.min(p.0),
                end: prev.0.max(p.0),
                up: prev.0 < p.0,
            });
        }
        prev = p;
        i += 1
    }
    let p = points[0];
    if p.0 == prev.0 && p.1 != prev.1 {
        vertical_vertices.push(Vertex {
            pos: prev.0,
            start: prev.1.min(p.1),
            end: prev.1.max(p.1),
            up: prev.1 < p.1,
        });
    } else {
        horizontal_vertices.push(Vertex {
            pos: prev.1,
            start: prev.0.min(p.0),
            end: prev.0.max(p.0),
            up: prev.0 < p.0,
        });
    }
    vertical_vertices.sort_unstable();
    horizontal_vertices.sort_unstable();
    for i in 0..vertical_vertices.len() - 1 {
        let v1 = &vertical_vertices[i];
        for &v2 in vertical_vertices.iter().skip(i + 1) {
            if v2.pos != v1.pos {
                break;
            }
            if (v2.start >= v1.start && v2.start <= v1.end)
                || (v2.end >= v1.start && v2.end <= v1.end)
            {
                panic!("Cannot handle overlapping vertices, {:?} {:?}", v1, v2);
            }
        }
    }
    for i in 0..horizontal_vertices.len() - 1 {
        let v1 = &horizontal_vertices[i];
        for &v2 in vertical_vertices.iter().skip(i + 1) {
            if v2.pos != v1.pos {
                break;
            }
            if (v2.start >= v1.start && v2.start <= v1.end)
                || (v2.end >= v1.start && v2.end <= v1.end)
            {
                panic!("Cannot handle overlapping vertices, {:?} {:?}", v1, v2);
            }
        }
    }
    let mut max_area = 0;
    for (i, &(x1, y1)) in points.iter().enumerate() {
        for &(x2, y2) in points.iter().skip(i + 1) {
            if x2 != x1 && y1 != y2 {
                let dx = x2.abs_diff(x1) + 1;
                let dy = y2.abs_diff(y1) + 1;
                let new_area = dx * dy;
                if new_area > max_area
                    && valid_rec(
                        (x1.min(x2) + 1, y1.min(y2) + 1),
                        (x1.max(x2) - 1, y1.max(y2) - 1),
                        &vertical_vertices,
                        &horizontal_vertices,
                    )
                {
                    max_area = new_area;
                }
            }
        }
    }
    max_area
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3"),
            24
        )
    }
}
