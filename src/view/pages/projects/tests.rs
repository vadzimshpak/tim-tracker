use crate::model::{ProjectId, WorkspaceId};
use crate::state::State;
use crate::view::navigation::Page;
use crate::viewmodel::projects::ProjectLevel;
use rune::{Env, Runtime};

fn projects_page() -> Runtime<State> {
    let state = State::on_page(Page::Projects);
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
    let store = rt.state.test_storage();
    assert_eq!(
        store.workspace(WorkspaceId(1)).unwrap().unwrap().title,
        "Workspace 1"
    );
    assert_eq!(
        store.project(ProjectId(1)).unwrap().unwrap().title,
        "Project 1"
    );
    assert_eq!(store.tasks_by_project(ProjectId(1)).unwrap().len(), 2);
    let first = rt.presented("task-1").unwrap().0;
    let second = rt.presented("task-2").unwrap().0;
    assert!(first[1] < second[1] && second[1] < rt.presented("add-task").unwrap().0[1]);
    rt.click("back-projects");
    rt.frame(7.);
    assert_eq!(
        rt.state.projects.level,
        ProjectLevel::Projects(WorkspaceId(1))
    );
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
    use crate::model::TaskId;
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
        let level = rt.state.projects.level;
        rt.click(&format!("rename-{kind}-1"));
        rt.frame(t + 0.1);
        assert_eq!(rt.state.projects.level, level);
        assert!(rt.presented("rename-input").is_some(), "{kind}");
        key(&mut rt, Key::Text(format!("  {title}  ")), t + 0.2);
        key(&mut rt, Key::Enter, t + 0.3);
        assert!(rt.state.editors.rename.is_none());
        let warnings = rt.key_warnings().unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        if kind != "task" {
            rt.click(&format!("{kind}-1"));
            rt.frame(t + 0.4);
        }
    }
    let store = rt.state.test_storage();
    assert_eq!(
        store.workspace(WorkspaceId(1)).unwrap().unwrap().title,
        "Acme Labs"
    );
    assert_eq!(store.project(ProjectId(1)).unwrap().unwrap().title, "Alpha");
    assert_eq!(store.task(TaskId(1)).unwrap().unwrap().title, "Design");
    assert_eq!(rt.state.selection.task, None);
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
    assert!(rt.state.editors.rename.is_some());
    key(&mut rt, Key::Text("Draft".into()), 5.);
    key(&mut rt, Key::Escape, 6.);
    assert!(rt.state.editors.rename.is_none());
    assert_eq!(
        rt.state
            .test_storage()
            .workspace(WorkspaceId(1))
            .unwrap()
            .unwrap()
            .title,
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
    assert!(rt.state.editors.rename.is_none());
    assert_eq!(
        rt.state
            .test_storage()
            .workspace(WorkspaceId(1))
            .unwrap()
            .unwrap()
            .title,
        "Workspace 1"
    );
}

#[test]
fn clicking_the_selected_task_again_stops_tracking_and_hides_the_rate() {
    use crate::model::TaskId;
    let mut rt = projects_page();
    let mut time = 0.1;
    let mut click = |rt: &mut Runtime<State>, key: &str| {
        rt.click(key);
        time += 0.3;
        rt.frame(time);
    };
    for key in [
        "add-workspace",
        "workspace-1",
        "add-project",
        "project-1",
        "add-task",
        "task-1",
    ] {
        click(&mut rt, key);
    }
    assert_eq!(rt.state.selection.task, Some(TaskId(1)));
    assert!(rt.presented("selected-task-rate").is_some());
    click(&mut rt, "task-1");
    assert!(rt.presented("selected-task-rate").is_none());
    assert_eq!(rt.state.selection.task, None);
    assert_eq!(rt.state.test_storage().workspaces().unwrap().len(), 1);
    assert_eq!(
        rt.state
            .test_storage()
            .projects_by_workspace(WorkspaceId(1))
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        rt.state
            .test_storage()
            .tasks_by_project(ProjectId(1))
            .unwrap()
            .len(),
        1
    );
    for key in ["task-1", "today", "timeline-play", "projects", "task-1"] {
        click(&mut rt, key);
    }
    assert_eq!(rt.state.selection.task, None);
    assert!(!rt.state.today.is_timer_running());
    assert!(rt.presented("selected-task-rate").is_none());
    let periods_day = rt.state.test_storage().today().unwrap().unwrap();
    let periods = periods_day.work_times();
    assert!(
        periods
            .iter()
            .all(|p| p.task_id() == Some(TaskId(1)) && !p.is_running())
    );
    for key in ["today", "timeline-play"] {
        click(&mut rt, key);
    }
    assert!(rt.presented("selected-task-rate").is_none());
    assert!(!rt.state.today.is_timer_running());
    assert!(rt.presented("app-toast").is_some());
    assert_eq!(rt.state.test_storage().workspaces().unwrap().len(), 1);
    assert_eq!(rt.state.today.running_task(), None);
    for key in ["projects", "task-1", "today", "timeline-play"] {
        click(&mut rt, key);
    }
    assert!(rt.presented("app-toast").is_none());
    assert_eq!(rt.state.today.running_task(), Some(TaskId(1)));
}

#[test]
fn task_selection_updates_the_path_and_only_affects_the_next_start() {
    use crate::model::TaskId;
    let mut rt = projects_page();
    let mut time = 0.1;
    let mut click = |rt: &mut Runtime<State>, key: &str| {
        time += 0.2;
        rt.click(key);
        rt.frame(time);
    };
    for key in [
        "add-workspace",
        "workspace-1",
        "add-project",
        "project-1",
        "add-task",
        "add-task",
        "task-1",
    ] {
        click(&mut rt, key);
    }
    assert_eq!(rt.state.selection.task, Some(TaskId(1)));
    assert_eq!(
        rt.state
            .selection
            .task
            .and_then(|id| rt.state.test_storage().task_path(id).unwrap()),
        Some(["Workspace 1", "Project 1", "Task 1"].map(String::from))
    );
    for key in ["today", "timeline-play", "projects", "task-2"] {
        click(&mut rt, key);
    }
    assert_eq!(rt.state.selection.task, Some(TaskId(2)));
    assert_eq!(
        rt.state
            .selection
            .task
            .and_then(|id| rt.state.test_storage().task_path(id).unwrap()),
        Some(["Workspace 1", "Project 1", "Task 2"].map(String::from))
    );
    let active_day = rt.state.test_storage().today().unwrap().unwrap();
    let active = &active_day.work_times()[0];
    assert!(active.is_running());
    assert_eq!(active.task_id(), Some(TaskId(1)));
    for key in ["today", "timeline-play", "timeline-play"] {
        click(&mut rt, key);
    }
    let periods_day = rt.state.test_storage().today().unwrap().unwrap();
    let periods = periods_day.work_times();
    let (active, history) = periods.split_last().unwrap();
    assert!(
        history
            .iter()
            .all(|p| !p.is_running() && p.task_id() == Some(TaskId(1)))
    );
    assert_eq!(active.task_id(), Some(TaskId(2)));
    assert!(active.is_running());
    assert_eq!(rt.state.test_storage().workspaces().unwrap().len(), 1);
}

#[test]
fn hourly_rate_dialog_edits_currency_and_inherits_from_the_direct_parent() {
    use crate::model::{Currency, TaskId, WorkspaceParams};
    let mut rt = projects_page();
    let mut t = 0.1;
    let mut click = |rt: &mut Runtime<State>, key: &str| {
        assert!(rt.presented(key).is_some(), "missing {key}");
        rt.click(key);
        t += 0.5;
        rt.frame(t);
        rt.settle_all();
        rt.frame(t + 0.1);
    };
    click(&mut rt, "add-workspace");
    click(&mut rt, "rate-workspace-1");
    assert_eq!(rt.state.projects.level, ProjectLevel::Workspaces);
    assert!(rt.presented("rate-mode-trigger").is_none());
    assert!(rt.presented("rate-input").is_some());
    rt.update(|s, _| s.editors.rate.as_mut().unwrap().rate.replace_text("42,50"));
    click(&mut rt, "rate-currency-trigger");
    click(&mut rt, "option1");
    assert_eq!(
        rt.state.editors.rate.as_ref().unwrap().currency,
        Currency::Eur
    );
    click(&mut rt, "rate-save");
    let base = WorkspaceParams::parse_rate("42.5", Currency::Eur).unwrap();
    assert_eq!(
        rt.state
            .test_storage()
            .workspace(WorkspaceId(1))
            .unwrap()
            .unwrap()
            .params,
        base
    );
    click(&mut rt, "workspace-1");
    click(&mut rt, "add-project");
    click(&mut rt, "rate-project-1");
    let [left, _, width, _] = rt.presented("hourly-rate-dialog").unwrap().0;
    for key in ["rate-mode-trigger", "rate-input", "rate-currency-trigger"] {
        let [x, _, w, _] = rt.presented(key).unwrap().0;
        assert!(
            x > left && x + w < left + width,
            "{key} must have side padding"
        );
    }
    assert!(rt.state.editors.rate.as_ref().unwrap().inherited);
    click(&mut rt, "rate-mode-trigger");
    click(&mut rt, "option1");
    assert!(!rt.state.editors.rate.as_ref().unwrap().inherited);
    rt.update(|s, _| s.editors.rate.as_mut().unwrap().rate.replace_text("75"));
    click(&mut rt, "rate-save");
    click(&mut rt, "project-1");
    click(&mut rt, "add-task");
    click(&mut rt, "rate-task-1");
    let draft = rt.state.editors.rate.as_ref().unwrap();
    assert_eq!(
        draft.parent,
        Some(WorkspaceParams::parse_rate("75", Currency::Eur).unwrap())
    );
    assert!(draft.inherited);
    assert_eq!(rt.state.selection.task, None);
    click(&mut rt, "rate-cancel");
    assert!(rt.state.editors.rate.is_none());
    assert_eq!(
        rt.state
            .test_storage()
            .task_params(TaskId(1))
            .unwrap()
            .unwrap()
            .hourly_rate
            .amount(),
        rust_decimal::Decimal::from(75)
    );
    let warnings = rt.key_warnings().unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
}

#[test]
fn hourly_rate_rejects_invalid_input_and_cancel_discards_changes() {
    use crate::model::{Currency, WorkspaceParams};
    let mut rt = projects_page();
    rt.click("add-workspace");
    rt.frame(1.);
    rt.click("rate-workspace-1");
    rt.frame(2.);
    rt.settle_all();
    rt.frame(2.1);
    rt.click("rate-input");
    rt.frame(3.);
    key(&mut rt, rune::Key::Text("bad".into()), 3.2);
    rt.click("rate-save");
    rt.frame(4.);
    assert!(rt.presented("rate-error").is_some());
    rt.update(|s, _| s.editors.rate.as_mut().unwrap().rate.replace_text("12,345"));
    rt.click("rate-save");
    rt.frame(4.5);
    assert!(rt.presented("rate-error").is_some());
    rt.click("rate-cancel");
    rt.frame(5.);
    assert!(rt.state.editors.rate.is_none());
    assert_eq!(
        rt.state
            .test_storage()
            .workspace(WorkspaceId(1))
            .unwrap()
            .unwrap()
            .params,
        WorkspaceParams::parse_rate("20", Currency::Usd).unwrap()
    );
}

#[test]
fn completing_an_active_task_stops_tracking_and_archives_it_in_its_project() {
    use crate::model::TaskId;
    let mut rt = projects_page();
    let mut t = 0.1;
    let mut click = |rt: &mut Runtime<State>, key: &str| {
        assert!(rt.presented(key).is_some(), "missing {key}");
        rt.click(key);
        t += 0.3;
        rt.frame(t);
        let warnings = rt.key_warnings().unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
    };
    for key in [
        "add-workspace",
        "workspace-1",
        "add-project",
        "add-project",
        "project-1",
        "add-task",
        "add-task",
        "task-1",
        "today",
        "timeline-play",
        "projects",
    ] {
        click(&mut rt, key);
    }
    let [x, _, width, _] = rt.presented("projects-path").unwrap().0;
    let [ax, _, aw, _] = rt.presented("toggle-archive").unwrap().0;
    assert!((x + width - ax - aw).abs() < 1.);
    let [px, _, pw, _] = rt.presented("rename-task-1").unwrap().0;
    assert!(rt.presented("complete-task-1").unwrap().0[0] >= px + pw);
    assert!(rt.state.today.is_timer_running());
    click(&mut rt, "complete-task-1");
    assert!(!rt.state.today.is_timer_running());
    assert_eq!(rt.state.selection.task, None);
    assert_eq!(rt.state.test_storage().workspaces().unwrap().len(), 1);
    assert!(rt.presented("selected-task-rate").is_none());
    let periods_day = rt.state.test_storage().today().unwrap().unwrap();
    let periods = periods_day.work_times();
    assert!(
        periods
            .iter()
            .all(|p| !p.is_running() && p.task_id() == Some(TaskId(1)))
    );
    assert!(rt.presented("task-1").is_none());
    assert!(rt.presented("task-2").is_some());
    click(&mut rt, "toggle-archive");
    assert!(rt.presented("completed-task-1").is_some());
    assert!(rt.presented("task-2").is_none());
    assert!(rt.presented("add-task").is_none());
    click(&mut rt, "toggle-archive");
    assert!(rt.presented("task-2").is_some());
    click(&mut rt, "back-projects");
    click(&mut rt, "project-2");
    click(&mut rt, "toggle-archive");
    assert!(rt.presented("archive-empty").is_some());
    assert!(rt.presented("completed-task-1").is_none());
}

#[test]
fn completing_a_different_selection_preserves_the_running_timer() {
    use crate::model::TaskId;
    let mut rt = projects_page();
    for (i, key) in [
        "add-workspace",
        "workspace-1",
        "add-project",
        "project-1",
        "add-task",
        "add-task",
        "task-1",
        "today",
        "timeline-play",
        "projects",
        "task-2",
        "complete-task-2",
    ]
    .into_iter()
    .enumerate()
    {
        rt.click(key);
        rt.frame(i as f64 + 1.);
    }
    assert_eq!(rt.state.selection.task, None);
    assert_eq!(rt.state.today.running_task(), Some(TaskId(1)));
    assert!(
        rt.state
            .test_storage()
            .task(TaskId(2))
            .unwrap()
            .unwrap()
            .is_completed()
    );
    rt.click("complete-task-1");
    rt.frame(13.);
    assert!(!rt.state.today.is_timer_running());
}

#[test]
fn retry_reopens_the_same_project_level_after_a_failed_load() {
    let mut rt = projects_page();
    let level = ProjectLevel::Projects(WorkspaceId(1));
    rt.update(|s, tx| {
        s.open_project_level(level);
        tx.instant();
    });
    rt.frame(0.2);
    assert!(rt.presented("retry-load").is_some());
    assert!(rt.presented("add-workspace").is_none());
    rt.update(|s, _| {
        s.test_storage_mut().create_workspace("Restored").unwrap();
    });
    rt.click("retry-load");
    rt.frame(0.3);
    assert_eq!(rt.state.projects.level, level);
    assert!(rt.presented("retry-load").is_none());
    assert!(rt.presented("add-project").is_some());
}
