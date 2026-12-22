use crate::model::workspace::{ProjectId, WorkspaceId};
use crate::state::State;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Env, Runtime};

fn projects_page() -> Runtime<State> {
    let state = State {
        page: Page::Projects,
        ..State::default()
    };
    let mut rt = Runtime::new(
        state,
        crate::view::mainview::view,
        (1000., 700.),
        Env::new(true, 1.),
    );
    rt.enable_key_warnings();
    rt.frame(0.);
    rt.frame(0.1);
    rt
}

#[test]
fn creates_and_navigates_the_hierarchy_from_an_empty_grid() {
    let mut rt = projects_page();
    let [left, top, width, _] = rt.presented("add-workspace").unwrap().0;
    assert!((190.0..350.0).contains(&width), "card width {width}");
    for (index, key) in [
        "add-workspace",
        "workspace-1",
        "add-project",
        "project-1",
        "add-task",
        "add-task",
    ]
    .iter()
    .enumerate()
    {
        rt.click(key);
        rt.frame(index as f64 + 1.);
        let warnings = rt.key_warnings().unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
    }
    let store = &rt.state.storage;
    assert_eq!(
        store.workspace(WorkspaceId(1)).unwrap().title,
        "Workspace 1"
    );
    assert_eq!(store.project(ProjectId(1)).unwrap().title, "Project 1");
    assert_eq!(store.tasks_by_project(ProjectId(1)).len(), 2);
    let first = rt.presented("task-1").unwrap().0;
    let second = rt.presented("task-2").unwrap().0;
    assert!(first[1] < second[1] && second[1] < rt.presented("add-task").unwrap().0[1]);
    rt.click("back-projects");
    rt.frame(7.);
    assert_eq!(rt.state.projects, ProjectLevel::Projects(WorkspaceId(1)));
    rt.click("back-workspaces");
    rt.frame(8.);
    let card = rt.presented("workspace-1").unwrap().0;
    assert_eq!([card[0], card[1]], [left, top]);
    assert!(rt.presented("add-workspace").unwrap().0[0] > left);
}

#[test]
fn grid_wraps_after_three_cards_at_desktop_width() {
    let mut rt = projects_page();
    for i in 1..=3 {
        rt.click("add-workspace");
        rt.frame(i as f64);
    }
    let first = rt.presented("workspace-1").unwrap().0;
    let add = rt.presented("add-workspace").unwrap().0;
    assert_eq!(first[0], add[0]);
    assert!(add[1] >= first[1] + first[3]);
}
