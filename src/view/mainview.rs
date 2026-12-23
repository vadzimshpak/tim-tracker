#[cfg(test)]
use crate::model::workspace::TaskId;
use crate::state::State;
use crate::view::layout::{content, sidebar, workspace_path};
use rune::{Cx, El, row};
use rune_kit::shell::Toolbar;
use rune_kit::{Kit, SplitView};

pub(crate) use sidebar::install_icons;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let k = Kit::neutral(cx.system_dark());
    let selected = s
        .selected_task
        .map(|id| -> crate::core::storage::StorageResult<_> {
            Ok((s.storage.task_path(id)?, s.storage.task_params(id)?))
        })
        .transpose();
    let path = match selected {
        Ok(selected) => {
            let (path, rate) = selected.unwrap_or_default();
            workspace_path::render(
                path.as_ref()
                    .map(|names| names.each_ref().map(String::as_str)),
                rate.as_ref(),
                &k,
            )
        }
        Err(error) => rune::text(error.to_string()),
    };

    let mut overlays = Vec::new();
    let main = row()
        .w_full()
        .children((!s.sidebar.is_open()).then(|| sidebar::compact(s, &k)))
        .child(content::render(s, &k, &mut overlays).grow(1.).min_w(0.));
    let shell = SplitView::new(main)
        .sidebar(
            &s.sidebar,
            |s: &mut State| &mut s.sidebar,
            sidebar::render(s, &k),
        )
        .toolbar(Toolbar::new().trailing(path))
        .build(&k);
    if let Some(notice) = &s.notice {
        overlays.push(notice.render(&k));
    }
    rune_kit::root(shell, overlays)
}

#[test]
fn compact_navigation_opens_reports_and_restores_sidebar_width() {
    use crate::view::navigation::Page;
    use rune::{Env, Runtime};

    let mut state = State::default();
    state.sidebar.set_width(280.);
    let mut rt = Runtime::new(state, view, (1000., 600.), Env::new(true, 1.));
    rt.enable_key_warnings();
    rt.frame(0.);
    rt.click("sidebar-toggle");
    rt.frame(0.1);
    rt.frame(1.);
    assert!(!rt.state.sidebar.is_open());
    for key in ["dashboard", "today", "projects", "reports", "settings"] {
        let [x, y, w, h] = rt.presented(&format!("compact-{key}")).unwrap().0;
        assert!(x >= 0. && x + w <= 64. && w > 0. && y + h <= 600.);
    }
    rt.click("compact-reports");
    rt.frame(1.1);
    assert_eq!(rt.state.page, Page::Reports);
    let [x, _, w, _] = rt.presented("page-reports").unwrap().0;
    assert!(x >= 48. && x + w <= 1000., "x={x}, w={w}");
    rt.click("sidebar-toggle");
    rt.frame(1.2);
    rt.frame(2.);
    assert!(rt.state.sidebar.is_open());
    assert_eq!(rt.state.sidebar.width(), 280.);
    assert_eq!(rt.state.page, Page::Reports);
    assert!(rt.presented("compact-navigation").is_none());
    assert!(rt.presented("reports").is_some());
    assert!(rt.key_warnings().unwrap().is_empty());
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
