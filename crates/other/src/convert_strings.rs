pub fn convert_strs_to_strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| n.to_string()).collect()
}
pub fn convert_strings_to_strs(names: &[String]) -> Vec<&str> {
    names.iter().map(|n| n.as_str()).collect()
}
