use std::str::FromStr;

#[derive(Debug)]
pub struct Light {
    pub num: usize,
    pub connections: Vec<usize>,
}

impl Light {
    pub fn connect(&mut self, light: usize) {
        if !self.connections.contains(&light) {
            self.connections.push(light);
        }
    }

    pub fn is_corner(&self) -> bool {
        self.connections.len() == 2
    }

    pub fn is_edge(&self) -> bool {
        self.connections.len() == 3
    }

    pub fn is_border(&self) -> bool {
        self.is_corner() || self.is_edge()
    }
}

#[derive(Debug)]
pub struct ParseLightError;

impl FromStr for Light {
    type Err = ParseLightError;

    fn from_str(s: &str) -> Result<Light, ParseLightError> {
        let parts: Vec<usize> = s.split(['-', ',']).map(|n| n.parse().unwrap()).collect();
        Ok(Light {
            num: parts[0],
            connections: parts[1..parts.len()].to_vec(),
        })
    }
}
