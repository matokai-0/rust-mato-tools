use std::cmp::Ord;

pub fn search_binary<T: Ord>(arr: &[T], value: &T) -> isize {
    let mut left: usize = 0;
    let mut right: usize = arr.len();

    while left < right {
        let mid = (left + right) / 2;

        if arr[mid] > *value {
            right = mid;
        } else if arr[mid] < *value {
            left = mid + 1;
        } else {
            return mid as isize;
        }
    }
    return -1;
}
