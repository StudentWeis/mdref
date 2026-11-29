use std::{fs, io::Write, path::Path};

#[expect(
    clippy::unwrap_used,
    reason = "failed fixture writes must fail the test"
)]
pub fn write_file<P: AsRef<Path>>(path: P, content: &str) {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    let mut file = fs::File::create(path).unwrap();
    file.write_all(content.as_bytes()).unwrap();
}
