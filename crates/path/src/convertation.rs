use std::path::PathBuf;

pub trait PathBufVecToStrings {
    fn to_strings(&self) -> Vec<String>;
}

impl PathBufVecToStrings for Vec<PathBuf> {
    fn to_strings(&self) -> Vec<String> {
        self.iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect()
    }
}
