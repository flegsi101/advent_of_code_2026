use std::ops::{Add, Index, IndexMut, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Coords {
    pub x: isize,
    pub y: isize,
}

impl Coords {
    pub fn new(x: isize, y: isize) -> Self {
        Coords { x, y }
    }

    pub fn up(&self, rhs: usize) -> Coords {
        Coords { x: self.x.sub(rhs as isize), y: self.y }
    }

    pub fn right(&self, rhs: usize) -> Coords {
        Coords { x: self.x, y: self.y.add(rhs as isize) }
    }

    pub fn down(&self, rhs: usize) -> Coords {
        Coords { x: self.x.add(rhs as isize), y: self.y }
    }

    pub fn left(&self, rhs: usize) -> Coords {
        Coords { x: self.x, y: self.y.sub(rhs as isize) }
    }

    pub fn up_save(&self, rhs: usize) -> Option<Coords> {
        let y = self.y.sub(rhs as isize);
        if y.lt(&0) { None } else { Some(Coords { x: self.x, y }) }
    }

    pub fn right_save(&self, rhs: usize, width: &isize) -> Option<Coords> {
        let x = self.x.add(rhs as isize);
        if x.ge(width) { None } else { Some(Coords { x, y: self.y }) }
    }

    pub fn down_save(&self, rhs: usize, height: &isize) -> Option<Coords> {
        let y = self.y.add(rhs as isize);
        if y.ge(height) { None } else { Some(Coords { x: self.x, y }) }
    }

    pub fn left_save(&self, rhs: usize) -> Option<Coords> {
        let x = self.x.sub(rhs as isize);
        if x.lt(&0) { None } else { Some(Coords { x, y: self.y }) }
    }

    pub fn to_idx(&self, width: usize) -> usize {
        (self.y * width as isize + self.x) as usize
    }

    pub fn adjacent(&self) -> [Coords; 4] {
        [self.up(1), self.right(1), self.down(1), self.left(1)]
    }
}

impl Add for Coords {
    type Output = Coords;

    fn add(self, rhs: Self) -> Self::Output {
        Coords { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

#[derive(Debug)]
pub struct Cell<T> {
    pub content: T,
    pub coords: Coords,
}

pub struct Cells<'a, T> {
    pub grid: &'a Grid<T>,
    pub coords: Coords,
}

impl<T: Copy> Iterator for Cells<'_, T> {
    type Item = Cell<T>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut x = self.coords.x + 1;
        let mut y = self.coords.y;
        if x.ge(&(self.grid.width as isize)) {
            x = 0;
            y += 1;
        }

        if y.ge(&(self.grid.height as isize)) {
            None
        } else {
            self.coords = Coords::new(x, y);
            Some(Cell { content: self.grid[&self.coords], coords: self.coords })
        }
    }
}

pub struct Grid<T> {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<T>,
}

impl<T: Copy> Grid<T> {
    pub fn new(width: usize, height: usize, cells: Vec<T>) -> Self {
        Grid { width, height, cells }
    }

    pub fn by(width: usize, height: usize, initial: T) -> Self {
        Grid { width, height, cells: vec![initial; width * height] }
    }

    pub fn get(&self, coords: Coords) -> Option<T> {
        if self.inside(&coords) { self.cells.get(coords.to_idx(self.width)).copied() } else { None }
    }

    pub fn inside(&self, coords: &Coords) -> bool {
        coords.x.ge(&0)
            && coords.x.lt(&(self.width as isize))
            && coords.y.ge(&0)
            && coords.y.lt(&(self.height as isize))
    }

    pub fn cells(&self) -> Cells<'_, T> {
        Cells { grid: self, coords: Coords::new(0, 0) }
    }

    pub fn size(&self) -> usize {
        self.width * self.height
    }
}

impl<T> IndexMut<&Coords> for Grid<T> {
    fn index_mut(&mut self, coords: &Coords) -> &mut Self::Output {
        &mut self.cells[coords.to_idx(self.width)]
    }
}

impl<T> Index<&Coords> for Grid<T> {
    type Output = T;

    fn index(&self, coords: &Coords) -> &Self::Output {
        &self.cells[coords.to_idx(self.width)]
    }
}

impl<'a, T: Copy> IntoIterator for &'a Grid<T> {
    type Item = Cell<T>;
    type IntoIter = Cells<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.cells()
    }
}
