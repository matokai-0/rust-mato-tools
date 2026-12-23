use std::collections::BTreeMap;

// input:
//   map_a_map_b_c
// output:
//   vec_a
//   map_b_c
pub fn split_double_map<K1: Clone, V1: Clone + Ord, V2: Clone>(
    map: &BTreeMap<K1, BTreeMap<V1, V2>>,
) -> (Vec<K1>, BTreeMap<V1, V2>) {
    let vec_a: Vec<K1> = map.keys().cloned().collect();
    let map_b_c: BTreeMap<V1, V2> = map
        .values()
        .flat_map(|inner| inner.iter())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    (vec_a, map_b_c)
}

// input:
//   vec_component //sorted
//   map_entity_map_component_value
// output:
//   vec_vec_entity
//   vec_vec_value
// WIP
// pub fn group_by(components: &Vec<String>, data: &BTreeMap<String, &BTreeMap<String, String>>) {
//     //
// }
