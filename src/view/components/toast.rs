use crate::state::State;
use rune::El;
use rune_kit::{Kit, Toast, ToastRegion};

pub enum Notice {
    TaskRequired,
    Message { title: String, description: String },
}

impl Notice {
    pub fn new(title: impl Into<String>, description: impl Into<String>) -> Self {
        Self::Message {
            title: title.into(),
            description: description.into(),
        }
    }

    pub fn render(&self, k: &Kit) -> El {
        let (title, description) = match self {
            Self::TaskRequired => (
                "Select a task",
                "Choose a task in Projects to start the timer.",
            ),
            Self::Message { title, description } => (title.as_str(), description.as_str()),
        };
        let toast = Toast::new("app-toast", title)
            .description(description)
            .on_close(|s: &mut State| s.notice = None)
            .build(k);
        ToastRegion::new().toast(toast).build(k)
    }
}

#[test]
fn notice_survives_navigation_and_can_be_dismissed() {
    use rune::{Env, Runtime};
    let mut state = State::default();
    state.notice = Some(Notice::new("Example", "Details"));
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
