#![forbid(unsafe_code)]

pub mod core;
pub mod model;
mod state;
pub mod storage;
pub mod view;
pub mod viewmodel;

use crate::view::mainview;
use rune::AppSpec;
pub use state::State;

fn main() {
    rune::App::new(AppSpec {
        poll: Some(view::timer::poll),
        ..AppSpec::new("TiM", (1000., 600.), State::default, mainview::view)
    })
    .run()
}
