use super::{Notice, State};
use crate::reports;
use crate::viewmodel::LoadState;
use rune::{Tx, WakeKey};
use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::Duration;

pub(super) type Export = JoinHandle<Result<Option<PathBuf>, String>>;
const EXPORT_WAKE: WakeKey = WakeKey::new(3);

impl State {
    pub(crate) fn export_report(&mut self, tx: &mut Tx) {
        let LoadState::Ready(Some(report)) = &self.reports.data else {
            return;
        };
        if self.export.is_some() {
            return;
        }
        let data = report.clone();
        let worker = std::thread::Builder::new()
            .name("report-export".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let path = rfd::FileDialog::new()
                    .set_title("Export work report")
                    .set_file_name(format!("TiM-{}-{}.pdf", data.from, data.to))
                    .add_filter("PDF", &["pdf"])
                    .save_file();
                let Some(path) = path else { return Ok(None) };
                let bytes = reports::export(&data)?;
                std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
                Ok(Some(path))
            });
        match worker {
            Ok(worker) => {
                self.export = Some(worker);
                tx.wake_after_key(EXPORT_WAKE, Duration::from_millis(100));
            }
            Err(error) => self.notice = Some(Notice::new("Export failed", error.to_string())),
        }
        tx.instant();
    }

    pub(crate) fn poll_export(&mut self, tx: &mut Tx) -> bool {
        let Some(worker) = self.export.take() else {
            return false;
        };
        if !worker.is_finished() {
            self.export = Some(worker);
            tx.wake_after_key(EXPORT_WAKE, Duration::from_millis(100));
            return false;
        }
        match worker.join() {
            Ok(Ok(Some(path))) => {
                self.notice = Some(Notice::new("PDF saved", path.display().to_string()))
            }
            Ok(Ok(None)) => {}
            Ok(Err(message)) => self.notice = Some(Notice::new("Export failed", message)),
            Err(_) => {
                self.notice = Some(Notice::new(
                    "Export failed",
                    "The PDF renderer stopped unexpectedly.",
                ))
            }
        }
        tx.instant();
        true
    }
}
