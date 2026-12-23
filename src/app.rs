use crate::state::State;
use crate::view::{mainview, timer};
use rune::AppSpec;

pub fn run() {
    mainview::install_icons();
    rune::App::new(AppSpec {
        poll: Some(timer::poll),
        ..AppSpec::new("TiM", (1000., 600.), State::default, mainview::view)
    })
    .run()
}
