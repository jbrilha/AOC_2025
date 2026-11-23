use std::{
    cmp::Ordering,
    collections::{BTreeSet, HashMap, HashSet},
    env,
    fmt::{self},
    fs::read_to_string,
};

use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

struct Manifold {
    pub start: (usize, usize),
    pub width: usize,
    pub splitters: Vec<(usize, usize)>,
}

impl Manifold {
    fn count_splits_part1(&mut self) -> usize {
        let mut beams = HashSet::new();
        beams.insert(self.start.0);
        let mut count = 0;

        self.splitters.iter().for_each(|s| {
            if beams.remove(&s.0) {
                count += 1;
                beams.insert(s.0 - 1);
                beams.insert(s.0 + 1);
            }
        });

        count
    }

    fn count_splits_part2(&mut self) -> usize {
        let adjs = get_adjs(&self.splitters);
        count_paths(*self.splitters.first().unwrap(), adjs)
    }
}

type Adjs = HashMap<(usize, usize), Vec<(usize, usize)>>;

fn get_adjs(splitters: &Vec<(usize, usize)>) -> Adjs {
    let len = splitters.len();
    let depth = splitters.last().unwrap().1;
    let mut adjs: Adjs = HashMap::new();
    for i in 0..len {
        let mut got_left = false;
        let mut got_right = false;
        let splitter = splitters[i];

        let mut adj = vec![];
        // warn!("{}.{}", splitter.0, splitter.1);
        for j in i..len {
            let s = splitters[j];
            if !got_left && splitter.0 == s.0 - 1 {
                got_left = true;
                adj.push(s);
            }
            if !got_right && splitter.0 == s.0 + 1 {
                got_right = true;
                adj.push(s);
            }
            if got_left && got_right {
                break;
            }
        }

        if !got_left {
            let terminal = (splitter.0 - 1, depth + 1);
            adjs.insert(terminal, vec![]);
            adj.push(terminal);
        }
        if !got_right {
            let terminal = (splitter.0 + 1, depth + 1);
            adjs.insert(terminal, vec![]);
            adj.push(terminal);
        }

        adjs.insert(splitter, adj);
    }

    adjs
}

fn count_rec(s: (usize, usize), adjs: &Adjs, counts: &mut HashMap<(usize, usize), usize>) -> usize {
    if let Some(&n) = counts.get(&s) {
        return n;
    }

    let children = adjs.get(&s).unwrap();
    let n = if children.is_empty() {
        1
    } else {
        children.iter().map(|&c| count_rec(c, adjs, counts)).sum()
    };

    counts.insert(s, n);
    n
}

fn count_paths(first: (usize, usize), adjs: Adjs) -> usize {
    let mut counts: HashMap<(usize, usize), usize> = HashMap::new();

    count_rec(first, &adjs, &mut counts)
}

impl fmt::Display for Manifold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "S @ {}:{} | {}\n",
            self.start.0, self.start.1, self.width
        )
        .unwrap();
        self.splitters.iter().for_each(|p| {
            write!(f, "split @ {}:{}", p.0, p.1).unwrap();

            write!(f, "\n").unwrap();
        });

        Ok(())
    }
}

fn read_manifold(filename: &str) -> Manifold {
    let mut splits = vec![];

    let input = read_to_string(filename).unwrap();
    let mut lines = input.lines();

    let start = (lines.next().unwrap().find('S').unwrap(), 0);
    let width = start.0 * 2;

    lines.enumerate().for_each(|(idx, l)| {
        l.char_indices().for_each(|(cidx, c)| {
            if c.eq(&'^') {
                splits.push((cidx, idx + 1));
            }
        });
    });

    Manifold {
        start,
        width,
        splitters: splits,
    }
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("debug")),
        )
        .init();

    let args: Vec<String> = env::args().collect();
    let file = &args[1];

    let mut manifold = read_manifold(file);
    // info!("{manifold}");

    info!("part1: {}", manifold.count_splits_part1());

    info!("part2: {}", manifold.count_splits_part2());

    //
}

#[cfg(test)]
mod tests {

    #[test]
    fn example_ok() {}
}
