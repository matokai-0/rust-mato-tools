// stores sorted data, position of value is id

pub struct Interner<T> {
    // sorted, position = Symbol id
    pub data: Vec<T>,
}

impl<T: Ord> Interner<T> {
    pub fn new() -> Self {
        Interner { data: Vec::new() }
    }
    /// get
    pub fn get_id(&self, value: &T) -> Option<usize> {
        self.data.binary_search(&value).ok()
    }
    /// resolve
    pub fn get_value(&self, id: usize) -> &T {
        &self.data[id]
    }
    /// intern
    pub fn add_value(&mut self, value: T) -> usize {
        let index = self.data.binary_search(&value).unwrap();
        self.data.insert(index, value);
        index
    }
}
