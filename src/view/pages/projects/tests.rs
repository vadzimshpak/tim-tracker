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

fn key(rt: &mut Runtime<State>, key: rune::Key, time: f64) {
    rt.key(rune::KeyEvent {
        key,
        mods: rune::Mods::NONE,
    });
    rt.frame(time);
}

#[test]
fn pencil_edits_names_in_place_without_opening_cards() {
    use crate::model::workspace::TaskId;
    use rune::Key;
    let mut rt = projects_page();
    for (index, (kind, title)) in [
        ("workspace", "Acme Labs"),
        ("project", "Alpha"),
        ("task", "Design"),
    ]
    .into_iter()
    .enumerate()
    {
        let t = index as f64 + 1.;
        rt.click(&format!("add-{kind}"));
        rt.frame(t);
        let level = rt.state.projects;
        rt.click(&format!("rename-{kind}-1"));
        rt.frame(t + 0.1);
        assert_eq!(rt.state.projects, level);
        assert!(rt.presented("rename-input").is_some(), "{kind}");
        key(&mut rt, Key::Text(format!("  {title}  ")), t + 0.2);
        key(&mut rt, Key::Enter, t + 0.3);
        assert!(rt.state.rename.is_none());
        let warnings = rt.key_warnings().unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        if kind != "task" {
            rt.click(&format!("{kind}-1"));
            rt.frame(t + 0.4);
        }
    }
    let store = &rt.state.storage;
    assert_eq!(store.workspace(WorkspaceId(1)).unwrap().title, "Acme Labs");
    assert_eq!(store.project(ProjectId(1)).unwrap().title, "Alpha");
    assert_eq!(store.task(TaskId(1)).unwrap().title, "Design");
}

#[test]
fn empty_title_and_escape_keep_the_original_name() {
    use rune::Key;
    let mut rt = projects_page();
    rt.click("add-workspace");
    rt.frame(1.);
    rt.click("rename-workspace-1");
    rt.frame(2.);
    key(&mut rt, Key::Text("   ".into()), 3.);
    key(&mut rt, Key::Enter, 4.);
    assert!(rt.state.rename.is_some());
    key(&mut rt, Key::Text("Draft".into()), 5.);
    key(&mut rt, Key::Escape, 6.);
    assert!(rt.state.rename.is_none());
    assert_eq!(
        rt.state.storage.workspace(WorkspaceId(1)).unwrap().title,
        "Workspace 1"
    );
}

#[test]
fn leaving_projects_discards_an_unconfirmed_edit() {
    let mut rt = projects_page();
    rt.click("add-workspace");
    rt.frame(1.);
    rt.click("rename-workspace-1");
    rt.frame(2.);
    key(&mut rt, rune::Key::Text("Draft".into()), 3.);
    rt.click("today");
    rt.frame(4.);
    rt.click("projects");
    rt.frame(5.);
    assert!(rt.state.rename.is_none());
    assert_eq!(
        rt.state.storage.workspace(WorkspaceId(1)).unwrap().title,
        "Workspace 1"
    );
}
