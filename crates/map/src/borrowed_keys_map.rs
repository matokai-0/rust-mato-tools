#[allow(unused)]
/// Map where keys live elsewhere; `values[i]` belongs to `keys[i]`.
/// keys.len() == values.len()
pub struct BorrowedKeysMap<'a, K, V> {
    keys: &'a [K],
    values: Vec<V>,
}

impl<'a, K, V> BorrowedKeysMap<'a, K, V> {
    pub fn new(keys: &'a [K], values: Vec<V>) -> Self {
        assert_eq!(keys.len(), values.len());
        Self { keys, values }
    }
}
