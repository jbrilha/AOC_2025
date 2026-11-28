use std::{
    collections::HashSet,
    env,
    fmt::{self},
    fs::read_to_string,
    hash::Hash,
};

use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

#[derive(Eq, PartialEq, Hash, Clone, Copy)]
struct JunctionBox {
    pub x: usize,
    pub y: usize,
    pub z: usize,
}

impl JunctionBox {
    fn distance_to(&self, other: &JunctionBox) -> usize {
        let a = self.x.abs_diff(other.x);
        let b = self.y.abs_diff(other.y);
        let c = self.z.abs_diff(other.z);

        a.pow(2) + b.pow(2) + c.pow(2)
    }
}

type Circuit = HashSet<JunctionBox>;

struct Playground {
    pub boxes: Vec<JunctionBox>,
}

impl fmt::Display for Playground {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\n").unwrap();
        self.boxes.iter().for_each(|b| write!(f, "{b}\n").unwrap());

        Ok(())
    }
}

struct Distance {
    pub a: JunctionBox,
    pub b: JunctionBox,
    pub dist: usize,
}

impl fmt::Display for Distance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} from {} to {}", self.dist, self.a, self.b)
    }
}

impl Playground {
    fn do_thing1(&mut self, count: usize) -> usize {
        let mut distances: Vec<Distance> = vec![];
        let mut circuits: Vec<Circuit> = vec![];

        self.boxes.iter().enumerate().for_each(|(idx, &b)| {
            circuits.push(HashSet::from([b]));
            self.boxes.iter().skip(idx + 1).for_each(|&bb| {
                let dist = Distance {
                    a: b,
                    b: bb,
                    dist: b.distance_to(&bb),
                };
                distances.push(dist);
            });
        });

        distances.sort_unstable_by(|a, b| a.dist.cmp(&b.dist));
        distances.truncate(count);
        distances.iter().for_each(|d| {
            let a = circuits.iter().position(|c| c.contains(&d.a)).unwrap();
            let b = circuits.iter().position(|c| c.contains(&d.b)).unwrap();
            if a != b {
                let bb = std::mem::take(&mut circuits[b]);
                circuits[a].extend(bb);
            }
        });

        circuits.sort_unstable_by(|a, b| b.len().cmp(&a.len()));
        circuits.truncate(3);
        circuits.iter().fold(1, |acc, c| c.len() * acc)
    }

    fn do_thing2(&mut self) -> usize {
        let mut distances: Vec<Distance> = vec![];
        let mut circuits: Vec<Circuit> = vec![];

        self.boxes.iter().enumerate().for_each(|(idx, &b)| {
            circuits.push(HashSet::from([b]));
            self.boxes.iter().skip(idx + 1).for_each(|&bb| {
                let dist = Distance {
                    a: b,
                    b: bb,
                    dist: b.distance_to(&bb),
                };
                distances.push(dist);
            });
        });

        let mut last = 0;
        distances.sort_unstable_by(|a, b| a.dist.cmp(&b.dist));
        distances.iter().for_each(|d| {
            let a = circuits.iter().position(|c| c.contains(&d.a)).unwrap();
            let b = circuits.iter().position(|c| c.contains(&d.b)).unwrap();
            if a != b {
                let bb = std::mem::take(&mut circuits[b]);
                circuits[a].extend(bb);
                last = d.a.x * d.b.x;
            }
        });

        last
    }
}

impl fmt::Display for JunctionBox {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[X: {}, Y: {}, Z: {}]", self.x, self.y, self.z)
    }
}

fn read_playground(filename: &str) -> Playground {
    let mut boxes = vec![];

    let input = read_to_string(filename).unwrap();
    input.lines().for_each(|l| {
        let parts: Vec<usize> = l
            .split(',')
            .map(|p| usize::from_str_radix(p, 10).unwrap())
            .collect();

        let boxx = JunctionBox {
            x: parts[0],
            y: parts[1],
            z: parts[2],
        };
        boxes.push(boxx);
    });

    Playground { boxes }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug")),
        )
        .init();

    let args: Vec<String> = env::args().collect();
    let file = &args[1];

    let mut playground = read_playground(file);

    info!("part1: {}", playground.do_thing1(1000));

    info!("part2: {}", playground.do_thing2());

    //
}

#[cfg(test)]
mod tests {

    #[test]
    fn example_ok() {}
}
