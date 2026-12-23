use std::path::PathBuf;

/// collect paths to jsons from folder and folders inside
/// if you have str of path, you can convert using PathBuf::from_str(path_str)
pub fn collect_files_from_directory(
    file_type: &str,
    directory: PathBuf,
) -> Result<Vec<PathBuf>, &str> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if !directory.is_dir() {
        return Err("path is not directory");
    }

    if let Ok(dirs) = directory.read_dir() {
        for dir_entry in dirs {
            let pat = dir_entry.unwrap().path();
            if pat.is_dir() {
                paths.append(&mut collect_files_from_directory(file_type, pat).unwrap());
            } else if pat.is_file() {
                if pat.extension().unwrap() == file_type {
                    paths.push(pat);
                }
            }
        }
    }
    Ok(paths)
}
