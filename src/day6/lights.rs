use std::{collections::HashMap, str::FromStr};

use crate::day6::light::Light;

pub struct Lights {
    lights: HashMap<usize, Light>,
}

#[derive(Debug)]
pub struct Grid {
    pub height: usize,
    pub width: usize,
    pub data: Vec<Vec<usize>>,
}

impl Grid {
    pub fn get(&self, row: usize, col: usize) -> usize {
        self.data[row][col]
    }
}

#[derive(Debug)]
pub struct ParseLightsError;

impl FromStr for Lights {
    type Err = ParseLightsError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut lights: HashMap<usize, Light> = s
            .lines()
            .map(|line| line.parse::<Light>().unwrap())
            .map(|light| (light.num, light))
            .collect();

        let reverse: Vec<(usize, usize)> = lights
            .values()
            .flat_map(|to| to.connections.iter().map(move |&from| (from, to.num)))
            .collect();

        for (from, to) in reverse {
            lights
                .entry(from)
                .or_insert(Light {
                    num: from,
                    connections: Vec::new(),
                })
                .connect(to);
        }

        Ok(Lights { lights: lights })
    }
}

impl Lights {
    fn get_light(&self, num: &usize) -> &Light {
        if let Some(light) = self.lights.get(num) {
            light
        } else {
            panic!("light {num} not found")
        }
    }

    pub fn get_filtered_neighbours(
        &self,
        num: &usize,
        predicate: impl Fn(&Light) -> bool,
    ) -> Vec<usize> {
        let mut result: Vec<usize> = self
            .get_light(&num)
            .connections
            .iter()
            .copied()
            .filter(|l| predicate(self.get_light(&l)))
            .collect();
        result.sort();
        result
    }

    pub fn build_grid(&self) -> Grid {
        let mut grid: Vec<Vec<usize>> = Vec::from([self.top_edge()]);
        let mut row = 0;
        while let Some(light) = self.next_edge_point(
            &grid[row],
            if row > 0 { Some(&grid[row - 1]) } else { None },
        ) {
            let path = self.next_path(light, &grid[row]);
            grid.push(path);
            row += 1;
        }

        Grid {
            width: grid[0].len(),
            height: grid.len(),
            data: grid,
        }
    }

    fn next_edge_point(&self, current: &Vec<usize>, prev: Option<&Vec<usize>>) -> Option<usize> {
        let light = self.get_light(&current[0]);
        for n in light.connections.iter() {
            if prev.is_some() && prev.unwrap().contains(n) {
                continue;
            }
            if current.contains(n) {
                continue;
            }
            return Some(n.to_owned());
        }
        None
    }

    fn next_path(&self, start: usize, prev: &Vec<usize>) -> Vec<usize> {
        let mut path: Vec<usize> = Vec::new();
        let mut current = self.get_light(&start);
        while !current.is_border() || path.is_empty() {
            path.push(current.num);
            let next = self.get_filtered_neighbours(&current.num, |l| {
                let not_in_path = !path.contains(&l.num);
                let not_in_prev = !prev.contains(&l.num);
                let neighbour_in_prev = l.connections.iter().any(|n| prev.contains(n));
                not_in_path && not_in_prev && neighbour_in_prev
            })[0];
            current = self.get_light(&next)
        }
        path.push(current.num);
        path
    }

    fn top_edge(&self) -> Vec<usize> {
        let mut current = self.find_corners()[0];
        let mut edge: Vec<usize> = Vec::from([current]);
        loop {
            current = self
                .get_filtered_neighbours(&current, |l| l.is_border() && !edge.contains(&l.num))[0];
            edge.push(current);
            if self.get_light(&current).is_corner() {
                break;
            }
        }
        edge
    }

    fn find_corners(&self) -> Vec<usize> {
        let mut corners: Vec<usize> = self
            .lights
            .values()
            .filter(|l| l.is_corner())
            .map(|l| l.num)
            .collect();
        corners.sort();
        corners
    }
}
