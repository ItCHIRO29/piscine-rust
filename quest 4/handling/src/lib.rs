use std::fs::File;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
// use std::fs::{self, File};

pub fn open_or_create<P: AsRef<Path>>(path: &P, content: &str) {
    // File::open(path).unwrap()
    let path = path.as_ref();

    if path.exists() {
        let mut file = OpenOptions::new().append(true).open(path).unwrap();

        file.write(content.as_bytes()).unwrap();
    } else {
        let mut file = File::create(path).unwrap();
        file.write(content.as_bytes()).unwrap();
    }
}
