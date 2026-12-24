use super::{Notice, State};
use crate::reports;
use crate::viewmodel::LoadState;
use rune::{Tx, WakeKey};
use std::path::PathBuf;
use std::thread::JoinHandle;
use std::time::Duration;

pub(crate) struct Export {
    worker: JoinHandle<Result<Option<PathBuf>, String>>,
    close_when_done: bool,
}
const EXPORT_WAKE: WakeKey = WakeKey::new(3);

#[test]
fn failed_export_releases_deferred_close_and_keeps_error_visible() {
    let mut rt = rune::Runtime::new(
        State::default(),
        |_, _| rune::el(),
        (600., 400.),
        rune::Env::new(true, 1.),
    );
    rt.update(|s, tx| {
        s.export = Some(Export {
            worker: std::thread::spawn(|| Err("Write failed".into())),
            close_when_done: false,
        });
        assert!(s.defer_close_for_export(tx));
        while !s.export.as_ref().unwrap().worker.is_finished() {
            std::thread::yield_now();
        }
        assert!(s.poll_export(tx));
        assert!(s.notice.is_some());
        assert!(!s.defer_close_for_export(tx));
    });
}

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
                reports::save(&path, &bytes).map_err(|e| e.to_string())?;
                Ok(Some(path))
            });
        match worker {
            Ok(worker) => {
                self.export = Some(Export {
                    worker,
                    close_when_done: false,
                });
                tx.wake_after_key(EXPORT_WAKE, Duration::from_millis(100));
            }
            Err(error) => self.notice = Some(Notice::new("Export failed", error.to_string())),
        }
        tx.instant();
    }

    pub(crate) fn defer_close_for_export(&mut self, tx: &mut Tx) -> bool {
        let Some(export) = &mut self.export else {
            return false;
        };
        export.close_when_done = true;
        self.notice = Some(Notice::new(
            "Export in progress",
            "TiM will close when the PDF export finishes. Complete or cancel the save dialog to continue.",
        ));
        tx.instant();
        true
    }

    pub(crate) fn poll_export(&mut self, tx: &mut Tx) -> bool {
        let Some(export) = self.export.take() else {
            return false;
        };
        if !export.worker.is_finished() {
            self.export = Some(export);
            tx.wake_after_key(EXPORT_WAKE, Duration::from_millis(100));
            return false;
        }
        match export.worker.join() {
            Ok(Ok(_)) if export.close_when_done => tx.quit(),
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
