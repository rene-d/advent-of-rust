//! [Day 21: Step Counter](https://adventofcode.com/2023/day/21)

struct Puzzle {
    garden: aoc::Grid<u8>,
    start: aoc::Coord,
    n: i32,
}

impl Puzzle {
    fn new(data: &str) -> Self {
        let garden = aoc::Grid::<u8>::parse(data);

        let start = garden.iter().find(|(_, c)| **c == b'S').unwrap().0;

        let n = garden.width();
        assert_eq!(n, garden.height());

        Self { garden, start, n }
    }

    /// Effectue un BFS unique sur le jardin infini jusqu'à `max_steps` pas
    /// et renvoie l'histogramme du nombre de cases par distance.
    ///
    /// Le jardin est pavé sur `(2k+1)²` copies, entouré d'une bordure
    /// de rochers : plus de `rem_euclid` ni de test de bornes dans la boucle.
    fn histogram(&self, max_steps: i32) -> Vec<u64> {
        let n = self.n;
        // nombre de copies nécessaires de chaque côté de la tuile centrale
        let reach = |d: i32| if d <= 0 { 0 } else { (d + n - 1) / n };
        let k = reach(max_steps - self.start.x)
            .max(reach(max_steps - self.start.y))
            .max(reach(self.start.x + max_steps + 1 - n))
            .max(reach(self.start.y + max_steps + 1 - n));
        let side = (2 * k + 1) * n + 2; // +2 : bordure
        let w = usize::try_from(side).unwrap();

        let nu = usize::try_from(n).unwrap();
        let mut free = vec![false; w * w];
        for y in 0..nu {
            // première ligne pavée de cette rangée de la tuile
            let row = &mut free[(y + 1) * w + 1..(y + 2) * w - 1];
            for (x, cell) in row.iter_mut().enumerate() {
                *cell = self.garden[(i32::try_from(x % nu).unwrap(), i32::try_from(y).unwrap())]
                    != b'#';
            }
            // recopie dans les autres tuiles verticales
            for dst in (y + 1 + nu..w - 1).step_by(nu) {
                free.copy_within((y + 1) * w..(y + 2) * w, dst * w);
            }
        }

        let max_steps = usize::try_from(max_steps).unwrap();
        let mut hist = vec![0_u64; max_steps + 1];

        let sx = usize::try_from(self.start.x + k * n + 1).unwrap();
        let sy = usize::try_from(self.start.y + k * n + 1).unwrap();
        let start = sy * w + sx;

        // BFS par couches : `free` sert aussi de marqueur « non visité »
        let mut current = vec![start];
        let mut next = Vec::new();
        free[start] = false;

        for count in &mut hist {
            *count = current.len() as u64;
            for &p in &current {
                for q in [p - 1, p + 1, p - w, p + w] {
                    if free[q] {
                        free[q] = false;
                        next.push(q);
                    }
                }
            }
            std::mem::swap(&mut current, &mut next);
            next.clear();
        }

        hist
    }

    /// Nombre de cases atteignables en exactement `steps` pas.
    fn count_from(hist: &[u64], steps: i32) -> u64 {
        let steps = usize::try_from(steps).unwrap();
        hist[..=steps].iter().skip(steps % 2).step_by(2).sum()
    }

    #[cfg(test)]
    fn count(&self, n: i32) -> u64 {
        Self::count_from(&self.histogram(n), n)
    }

    /// Renvoie (partie 1, partie 2) à partir d'un seul BFS.
    fn solve(&self, steps1: i32, steps2: i32) -> (u64, u64) {
        // la courbe du nombre de cases est parabolique
        let t = steps2 / self.n;
        let x0 = steps2 % self.n;
        let max_steps = steps1.max(x0 + 2 * self.n);

        let hist = self.histogram(max_steps);

        let y0 = Self::count_from(&hist, x0);
        let y1 = Self::count_from(&hist, x0 + self.n);
        let y2 = Self::count_from(&hist, x0 + self.n * 2);

        let a = y2 - 2 * y1 + y0;
        let b = y1 - y0;
        let t = u64::try_from(t).unwrap();

        (
            Self::count_from(&hist, steps1),
            a * t * (t - 1) / 2 + b * t + y0,
        )
    }
}

/// # Panics
#[must_use]
pub fn solve(data: &str) -> (u64, u64) {
    let puzzle = Puzzle::new(data);
    puzzle.solve(64, 26_501_365)
}
pub fn main() {
    let args = aoc::parse_args();
    args.run(solve);
}

#[cfg(test)]
mod test {
    use super::*;

    const TEST_INPUT: &str = include_str!("test.txt");

    #[test]
    fn test01() {
        let puzzle = Puzzle::new(TEST_INPUT);
        assert_eq!(puzzle.count(6), 16);
    }

    #[test]
    fn test02() {
        let puzzle = Puzzle::new(TEST_INPUT);
        assert_eq!(puzzle.count(10), 50);
        assert_eq!(puzzle.count(50), 1594);
        assert_eq!(puzzle.count(100), 6536);
        // assert_eq!(puzzle.big_count(500), 167004);
        // assert_eq!(puzzle.big_count(1000), 668697);
        // assert_eq!(puzzle.big_count(5000), 16733044);
    }
}
