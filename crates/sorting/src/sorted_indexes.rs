pub fn get_sorted_indexes<T: Ord>(array_in: &[T]) -> Vec<usize> {
    let mut indexes: Vec<usize> = (0..array_in.len()).collect();
    indexes.sort_by(|&a, &b| array_in[a].cmp(&array_in[b]));
    indexes
}
