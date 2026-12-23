use serde_json::{Map, Value};
use std::collections::BTreeMap;

pub trait Extention {
    fn to_btreemap_value(&self) -> BTreeMap<String, Value>;
    fn to_btreemap_string(&self) -> BTreeMap<String, String>;
}

impl Extention for Map<String, Value> {
    fn to_btreemap_value(&self) -> BTreeMap<String, Value> {
        let mut map: BTreeMap<String, Value> = BTreeMap::new();
        for (k, v) in self {
            map.insert(k.clone(), v.clone());
        }
        map
    }
    fn to_btreemap_string(&self) -> BTreeMap<String, String> {
        let mut map: BTreeMap<String, String> = BTreeMap::new();
        for (k, v) in self {
            map.insert(k.clone(), v.to_string());
        }
        map
    }
}
