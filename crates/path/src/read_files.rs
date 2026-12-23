use std::fs;

/// example: read one file
pub fn read_file(path: &str) -> Result<String, std::io::Error> {
    fs::read_to_string(path)
}

pub fn read_files(paths: Vec<String>) -> Option<Vec<String>> {
    let mut strings: Vec<String> = vec![];
    for path in paths {
        let string = fs::read_to_string(&path);
        if let Ok(valid_string) = string {
            strings.push(valid_string);
        }
    }
    if strings.is_empty() {
        return None;
    }
    Some(strings)
}
