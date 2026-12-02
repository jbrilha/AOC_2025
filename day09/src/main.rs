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
struct Tile {
    pub x: usize,
    pub y: usize,
}

impl Tile {
    fn area_with(&self, other: &Tile) -> usize {
        let dx = self.x.abs_diff(other.x);
        let dy = self.y.abs_diff(other.y);

        (dx + 1) * (dy + 1)
    }
}

struct Theater {
    pub tiles: Vec<Tile>,
}

impl fmt::Display for Theater {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\n").unwrap();
        self.tiles.iter().for_each(|b| write!(f, "{b}\n").unwrap());

        Ok(())
    }
}

impl Theater {
    fn do_thing1(&mut self) -> usize {
        let mut max_area = 0;

        self.tiles.iter().enumerate().for_each(|(idx, &b)| {
            self.tiles.iter().skip(idx + 1).for_each(|&bb| {
                max_area = max_area.max(b.area_with(&bb));
            });
        });

        max_area
    }

    fn do_thing2(&mut self) -> usize {
        0
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[X: {}, Y: {}]", self.x, self.y)
    }
}

fn read_playground(filename: &str) -> Theater {
    let mut boxes = vec![];

    let input = read_to_string(filename).unwrap();
    input.lines().for_each(|l| {
        let parts: Vec<usize> = l
            .split(',')
            .map(|p| usize::from_str_radix(p, 10).unwrap())
            .collect();

        let boxx = Tile {
            x: parts[0],
            y: parts[1],
        };
        boxes.push(boxx);
    });

    Theater { tiles: boxes }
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
    // info!("{playground}");

    info!("part1: {}", playground.do_thing1());

    info!("part2: {}", playground.do_thing2());

    //
}

#[cfg(test)]
mod tests {

    #[test]
    fn example_ok() {}
}
