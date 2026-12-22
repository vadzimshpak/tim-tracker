#[cfg(test)]
use crate::model::workspace::TaskId;
use crate::state::State;
use crate::view::layout::{content, sidebar, workspace_path};
use rune::{Cx, El};
use rune_kit::shell::Toolbar;
use rune_kit::{Kit, SplitView};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Kit::neutral(cx.system_dark());
    let path = s.selected_task.and_then(|id| s.storage.task_path(id));
    let rate = s.selected_task.and_then(|id| s.storage.task_params(id));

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
        use crate::model::workspace::{ItemId, ProjectId, WorkspaceId};
        use crate::viewmodel::projects::ProjectLevel;
        let storage = s.storage.as_mut();
        ProjectLevel::Workspaces.add(storage).unwrap();
        ProjectLevel::Projects(WorkspaceId(1)).add(storage).unwrap();
        ProjectLevel::Tasks(ProjectId(1)).add(storage).unwrap();
        s.selected_task = Some(TaskId(1));
        storage
            .rename(ItemId::Task(TaskId(1)), &"Long task name ".repeat(30))
            .unwrap();
        tx.instant();
    });
    rt.frame(3.);
    let [left, _, width, _] = rt.presented("workspace-path").unwrap().0;
    assert!(left >= rt.state.sidebar.width() && left + width <= 1000.);
    let [x, _, w, _] = rt.presented("selected-task-rate").unwrap().0;
    assert!(x > left && w > 0. && x + w <= 1000.);
}
