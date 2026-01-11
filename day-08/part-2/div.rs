use std::collections::HashMap;
use std::env::args;
use std::time::Instant;

fn main() {
    let now = Instant::now();
    let output = run(&args().nth(1).expect("Please provide an input"));
    let elapsed = now.elapsed();
    println!("_duration:{}", elapsed.as_secs_f64() * 1000.);
    println!("{}", output);
}

#[derive(Hash, Eq, PartialEq, Debug)]
struct Point {
    x: isize,
    y: isize,
    z: isize,
}

fn d(p1: &Point, p2: &Point) -> isize {
    (p1.x - p2.x).pow(2) + (p1.y - p2.y).pow(2) + (p1.z - p2.z).pow(2)
}

struct DSU {
    // Disjoint-Set-Union
    parents: Vec<usize>,
    count: usize,
}

impl DSU {
    fn new(size: usize) -> DSU {
        DSU {
            parents: (0..size).map(|i| i).collect(),
            count: size,
        }
    }

    fn len(&self) -> usize {
        self.parents.len()
    }

    fn find(&self, x: usize) -> usize {
        let mut curr = x;
        while self.parents[curr] != curr {
            curr = self.parents[curr]
        }
        curr
    }

    fn merge(&mut self, a: usize, b: usize) {
        let parent_a = self.find(a);
        let parent_b = self.find(b);

        if parent_a != parent_b {
            self.parents[parent_b] = parent_a;
            self.count -= 1;
        }
    }
}

fn parse_input(input: &str) -> Vec<Point> {
    input
        .split('\n')
        .map(|line| {
            let mut coord_iter = line.split(',').into_iter();

            let mut get_next_coord = || coord_iter.next().unwrap().parse::<isize>().unwrap();

            Point {
                x: get_next_coord(),
                y: get_next_coord(),
                z: get_next_coord(),
            }
        })
        .collect()
}

fn compute_dists(points: &Vec<Point>) -> Vec<(isize, usize, usize)> {
    let mut dists: Vec<(isize, usize, usize)> = Vec::new();
    points.iter().enumerate().for_each(|(i1, p1)| {
        points.iter().enumerate().skip(i1 + 1).for_each(|(i2, p2)| {
            let dist = d(p1, p2);
            dists.push((dist, i1, i2));
        });
    });

    dists.sort_unstable_by(|(d1, _, _), (d2, _, _)| d1.cmp(d2));
    dists
}

fn run(input: &str) -> isize {
    let points = parse_input(input);

    let dists = compute_dists(&points);

    let mut dsu = DSU::new(points.len());
    for (_, i1, i2) in dists {
        dsu.merge(i1, i2);
        if dsu.count == 1 {
            return points[i1].x * points[i2].x;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_test() {
        assert_eq!(
            run("162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689"),
            25272
        )
    }
}
