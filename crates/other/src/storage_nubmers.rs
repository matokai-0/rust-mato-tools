pub struct StorageNumbers {
    data: Vec<usize>,
    size: usize,
}

impl StorageNumbers {
    pub fn new() -> Self {
        Self {
            data: Vec::new(),
            size: 0,
        }
    }
    pub fn get(&mut self) -> usize {
        match self.data.pop() {
            Some(i) => i,
            None => {
                self.size += 1;
                self.size
            }
        }
    }
    pub fn take(&mut self, data: usize) {
        self.data.push(data);
    }
    pub fn contains(&self, data: usize) -> bool {
        self.data.contains(&data)
    }
}
