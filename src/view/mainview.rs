use crate::model::workspace::TaskId;
use crate::state::State;
use crate::view::layout::{content, sidebar, workspace_path};
use rune::{Cx, El};
use rune_kit::shell::Toolbar;
use rune_kit::{Kit, SplitView};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Kit::neutral(cx.system_dark());
    let path = s.storage.task_path(s.selected_task);
    let rate = if s.selected_task == TaskId::UNASSIGNED {
        None
    } else {
        s.storage.task_params(s.selected_task)
    };

    let mut overlays = Vec::new();
    let shell = SplitView::new(content::render(s, &k, &mut overlays))
        .sidebar(
            &s.sidebar,
            |s: &mut State| &mut s.sidebar,
            sidebar::render(s, &k),
        )
        .toolbar(Toolbar::new().trailing(workspace_path::render(path, rate, &k)))
        .build(&k);
    rune_kit::root(shell, overlays)
}

#[test]
fn workspace_path_stays_at_the_top_right_when_sidebar_toggles() {
    use rune::{Env, Runtime};

    let mut rt = Runtime::new(State::default(), view, (1000., 600.), Env::new(true, 1.));
    rt.frame(0.);
    assert!(rt.presented("selected-task-rate").is_none());
    let mut initial_margin = None;
    for (i, open) in [true, false, true].into_iter().enumerate() {
        if i > 0 {
            rt.click("sidebar-toggle");
            rt.frame(i as f64);
        }
        rt.frame(i as f64 + 0.8);
        assert_eq!(rt.state.sidebar.is_open(), open);
        let [left, top, width, height] = rt.presented("workspace-path").unwrap().0;
        let margin = 1000.0 - left - width;
        assert!((0.0..=24.0).contains(&margin), "margin = {margin}");
        assert!((margin - *initial_margin.get_or_insert(margin)).abs() < 1.0);
        assert!(width > 0.0 && top >= 0.0 && top + height <= 48.0);
    }

    rt.update(|s, tx| {
        s.today
            .toggle_timer(s.storage.as_mut(), s.selected_task, chrono::Local::now())
            .unwrap();
        let task_id = TaskId(1);
        s.selected_task = task_id;
        let project_id = s.storage.task(TaskId::UNASSIGNED).unwrap().project_id;
        s.storage
            .save_task(crate::model::workspace::Task {
                id: task_id,
                project_id,
                title: "Long task name ".repeat(30),
                description: String::new(),
                completed: false,
                params: Default::default(),
            })
            .unwrap();
        tx.instant();
    });
    rt.frame(3.);
    let [left, _, width, _] = rt.presented("workspace-path").unwrap().0;
    assert!(left >= rt.state.sidebar.width() && left + width <= 1000.);
    let [x, _, w, _] = rt.presented("selected-task-rate").unwrap().0;
    assert!(x > left && w > 0. && x + w <= 1000.);
}
