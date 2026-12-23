use std::path::PathBuf;

pub(super) fn database_path() -> Result<PathBuf, String> {
    let root = if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    let dir = root
        .filter(|p| p.is_absolute())
        .ok_or("Cannot locate the user data directory.")?
        .join("TiM");
    std::fs::create_dir_all(&dir)
        .map_err(|error| format!("Cannot create {}: {error}", dir.display()))?;
    Ok(dir.join("tim.sqlite3"))
}
