use crate::state::State;
use crate::view::timer::APP_NAME;
use rune::{AppHandle, Tray, TrayEvent, TrayIcon, TrayItem, TraySpec};

pub(super) fn install(handle: AppHandle<State>) -> Option<Tray> {
    if rune::is_headless() {
        return None;
    }

    let pixels = include_bytes!(concat!(env!("OUT_DIR"), "/tray.rgba"));
    let spec = TraySpec::new(
        "tim-tracker",
        APP_NAME,
        TrayIcon::rgba(32, 32, pixels.to_vec()),
    )
    .tooltip(APP_NAME)
    .menu(vec![
        TrayItem::action("open", format!("Open {APP_NAME}")),
        TrayItem::Separator,
        TrayItem::action("exit", "Exit"),
    ]);
    match Tray::new(spec, move |event| match event {
        TrayEvent::Activate { token: Some(token) } => handle.activate(token),
        TrayEvent::Activate { token: None } => handle.open(),
        TrayEvent::Menu(id) if id == "open" => handle.open(),
        TrayEvent::Menu(id) if id == "exit" => handle.request_quit(),
        _ => {}
    }) {
        Ok(tray) if tray.host_shown() == Some(true) => Some(tray),
        Ok(_) => None,
        Err(error) => {
            eprintln!("System tray unavailable: {error:?}");
            None
        }
    }
}
