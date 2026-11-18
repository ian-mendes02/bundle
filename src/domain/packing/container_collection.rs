use super::Container;

#[derive(Debug, Clone)]
pub struct ContainerCollection {
    containers: Vec<Container>,
    idx: usize,
    size: usize,
}

impl ContainerCollection {
    pub fn best_fit(&mut self, target_volume: f32) -> Container {
        for (i, c) in self.containers.iter().enumerate() {
            self.idx = i;
            if c.volume >= target_volume {
                return c.clone();
            }
        }

        self.containers.last().unwrap().clone()
    }
}

impl Iterator for ContainerCollection {
    type Item = Container;

    fn next(&mut self) -> Option<Self::Item> {
        if self.idx == self.size - 1 {
            None
        } else {
            self.idx += 1;
            Some(self.containers[self.idx].clone())
        }
    }
}

impl From<Vec<Container>> for ContainerCollection {
    #[inline]
    fn from(value: Vec<Container>) -> Self {
        Self {
            size: value.len(),
            containers: value,
            idx: 0,
        }
    }
}

impl From<&Vec<Container>> for ContainerCollection {
    #[inline]
    fn from(value: &Vec<Container>) -> Self {
        Self {
            size: value.len(),
            containers: value.clone(),
            idx: 0,
        }
    }
}
