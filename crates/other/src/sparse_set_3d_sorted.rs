pub struct SparseSet3dSorted<T> {
    pub data: Vec<Vec<T>>,
}
impl<T: Ord> SparseSet3dSorted<T> {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }
    pub fn get_value(&self, index_1: usize, index_2: usize) -> &T {
        &self.data[index_1][index_2]
    }
    pub fn get_index(&self, index_1: usize, value: T) -> Result<usize, usize> {
        *&self.data[index_1].binary_search(&value)
    }
}
