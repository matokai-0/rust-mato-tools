use crate::extention_map::Extention;
use serde_json::{Map, Value};
use std::collections::BTreeMap;

// collect_data_from_string ----
/// deserialize
pub fn craft_map(string: &str) -> BTreeMap<String, String> {
    let serde_map: Map<String, Value> = match serde_json::from_str(&string) {
        Ok(x) => x,
        Err(e) => {
            println!("{}", string);
            eprintln!("error: json_to_map.rs: craft_map error:{}", e);
            Map::new()
        }
    };
    serde_map.to_btreemap_string()
}

/// deserialize
pub fn craft_maps(strings: &Vec<String>) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for path in strings {
        let mut map_temp = craft_map(path);
        map.append(&mut map_temp);
    }
    map
}
