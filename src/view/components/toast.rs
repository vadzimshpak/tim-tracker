use crate::state::State;
use rune::El;
use rune_kit::{Kit, Toast, ToastRegion};

pub struct Notice {
    title: String,
    description: String,
}

impl Notice {
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
        }
    }

    pub fn render(&self, k: &Kit) -> El {
        let toast = Toast::new("app-toast", &self.title)
            .description(&self.description)
            .on_close(|s: &mut State| s.notice = None)
            .build(k);
        ToastRegion::new().toast(toast).build(k)
    }
}

#[test]
fn notice_survives_navigation_and_can_be_dismissed() {
    use rune::{Env, Runtime};
    let state = State {
        notice: Some(Notice::new("Example", "Details")),
        ..State::default()
    };
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 600.),
        Env::new(true, 1.),
    );
    rt.frame(0.);
    rt.click("today");
    rt.frame(0.5);
    assert_eq!(
        rt.state.navigation.page,
        crate::view::navigation::Page::Today
    );
    assert!(rt.presented("app-toast").is_some());
    rt.click("close");
    rt.frame(1.);
    assert!(rt.state.notice.is_none());
}
