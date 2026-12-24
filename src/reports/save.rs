use std::io::{self, Write};
use std::path::Path;
use tempfile::NamedTempFile;

pub fn save(path: &Path, bytes: &[u8]) -> io::Result<()> {
    replace(path, |file| file.write_all(bytes))
}

fn replace(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> io::Result<()>,
) -> io::Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("Invalid report path"))?;
    let mut temporary = NamedTempFile::new_in(parent)?;
    write(temporary.as_file_mut())?;
    temporary.as_file().sync_all()?;
    temporary.persist(path).map_err(|error| error.error)?;
    Ok(())
}

#[test]
fn failed_write_preserves_previous_report_and_cleans_up() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("report.pdf");
    save(&path, b"old").unwrap();
    let result = replace(&path, |file| {
        file.write_all(b"partial")?;
        Err(io::Error::other("write failed"))
    });
    assert!(result.is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"old");
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    save(&path, b"complete").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"complete");
}
