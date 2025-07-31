use std::path::Path;
use std::fs;
pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
    // todo!()
    fs::write(path, content).unwrap();
}
