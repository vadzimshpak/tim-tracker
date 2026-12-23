use crate::state::State;
use crate::storage::sqlite::SqliteStorage;
use crate::view::{mainview, timer};
use rune::AppSpec;
use std::path::PathBuf;

fn database_path() -> Result<PathBuf, String> {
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

pub fn run() -> Result<(), String> {
    let path = database_path()?;
    let storage = SqliteStorage::open(&path)
        .map_err(|error| format!("Cannot open {}: {error}", path.display()))?;
    let recovered = storage.recovered_timer;
    let mut state = State::with_storage(Box::new(storage));
    if recovered {
        state.notice = Some(crate::view::components::toast::Notice::new(
            "Timer stopped",
            "Tracking ended at the last saved time. Start the timer to continue.",
        ));
    }
    mainview::install_icons();
    AppSpec {
        poll: Some(timer::poll),
        ..AppSpec::without_init("TiM", (1000., 600.), mainview::view)
    }
    .with_state(state)
    .run();
    Ok(())
}
