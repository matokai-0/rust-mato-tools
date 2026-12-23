use std::collections::BTreeMap;

pub trait BTreeMapExt<K, V> {
    fn clone_keys(&self) -> Vec<K>
    where
        K: Clone;
    fn clone_values(&self) -> Vec<V>
    where
        V: Clone;
}

impl<K, V> BTreeMapExt<K, V> for BTreeMap<K, V> {
    fn clone_keys(&self) -> Vec<K>
    where
        K: Clone,
    {
        self.keys().cloned().collect()
    }

    fn clone_values(&self) -> Vec<V>
    where
        V: Clone,
    {
        self.values().cloned().collect()
    }
}
