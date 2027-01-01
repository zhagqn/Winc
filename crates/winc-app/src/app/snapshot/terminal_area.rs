//! 编辑器终端：移动时保留会话，复用文件标签的拖放和窗格，并可移回面板。

use super::*;
use crate::app::terminal::TermTab;
use crate::app::workspace::panes::TabDrop;
use winc_editor::panes::Axis;
use winc_pty::protocol::Line;

fn terminal_app(name: &str) -> (App, PathBuf, DocumentId) {
    let dir = sample_folder(name);
    let mut app = app_with(&dir.join("short.rs"), false);
    let file = app.editor.active().unwrap().id;
    app.config.terminal_enabled = Some(true);
    app.terminal.primary.open = true;
    app.terminal.height = crate::app::terminal::DEFAULT_HEIGHT;
    app.relayout();
    let mut tab = TermTab::new(1, app.terminal_size());
    tab.name = "session".into();
    tab.rows[0] = Line {
        text: "retained output".into(),
        ..Line::default()
    };
    app.terminal.tabs.push(tab);
    app.focus = Focus::Terminal;
    paint(&mut app);
    (app, dir, file)
}

#[cfg(unix)]
fn kept_editor_and_panel(name: &str) -> (App, PathBuf, PathBuf) {
    let (mut app, dir, _) = terminal_app(name);
    app.store.state_path = Some(dir.join("state.json"));
    app.terminal.tabs.push(TermTab::new(2, app.terminal_size()));
    let log = app.attach_recording_helper(&dir);
    app.keep_terminal(1, true);
    app.keep_terminal(2, true);
    assert_eq!(app.terminal_keeps_running(1), Some(true));
    assert_eq!(app.terminal_keeps_running(2), Some(true));
    app.move_terminal_to_editor();
    assert!(app.editor.active().unwrap().terminal);
    (app, dir, log)
}

#[cfg(unix)]
#[test]
fn leaving_a_folder_keeps_editor_and_panel_terminals() {
    use winc_pty::protocol::ToHelper;

    for switch in [false, true] {
        let (mut app, dir, log) = kept_editor_and_panel(&format!("terminal-leave-{switch}"));
        app.set_terminal_open(false);
        let original = app.terminal_session_with_tabs(&[]).unwrap().kept;
        assert_eq!(original.len(), 2);
        assert!(original.iter().all(|name| !name.is_empty()));
        if switch {
            let next = dir.join("src");
            app.switch_folder(&next);
            assert_eq!(app.session_key(), Some(next));
        } else {
            app.close_folder();
            assert!(app.session_key().is_none());
        }
        assert!(!app.terminal_connected());
        let saved = app.state.session_for(&dir).unwrap();
        assert_eq!(saved.terminal.as_ref().unwrap().kept, original);
        for message in app.sent_to_helper(&log) {
            assert!(!matches!(message, ToHelper::Close { .. }), "{message:?}");
        }
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn closing_a_kept_editor_tab_closes_only_its_own_session() {
    use winc_pty::protocol::ToHelper;

    let (mut app, dir, log) = kept_editor_and_panel("terminal-editor-keep-close");
    let index = app.editor.active.unwrap();
    app.window.session_due = false;
    app.close_tab(index);
    let closed: Vec<_> = app
        .sent_to_helper(&log)
        .into_iter()
        .filter_map(|message| match message {
            ToHelper::Close { tab } => Some(tab),
            _ => None,
        })
        .collect();
    assert_eq!(closed, [1]);
    assert!(app.window.session_due);
    assert_eq!(app.terminal.tab().unwrap().id, 2);
    assert_eq!(app.terminal_keeps_running(2), Some(true));
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn terminal_editor_alt_drag_moves_a_single_live_session_instead_of_duplicating_it() {
    let (mut app, dir, file) = terminal_app("terminal-editor-alt");
    app.move_terminal_to_editor();
    paint(&mut app);
    let terminal = app.editor.active().unwrap().id;
    let source = app.editor.panes.focused;
    app.pointer.modifiers = winit::keyboard::ModifiersState::ALT;
    app.drop_tabs(
        &[terminal],
        terminal,
        TabDrop::Split {
            pane: source,
            axis: Axis::Row,
            before: false,
        },
        true,
    );
    paint(&mut app);
    assert_eq!(
        app.editor
            .tabs()
            .iter()
            .map(|doc| doc.id)
            .collect::<Vec<_>>(),
        [terminal]
    );
    let other = app
        .editor
        .panes
        .others
        .iter()
        .find(|pane| pane.id == source)
        .unwrap();
    assert_eq!(other.tabs, [file]);
    assert_eq!(
        app.terminal
            .all_tabs()
            .map(|tab| tab.id)
            .collect::<Vec<_>>(),
        [1]
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn renaming_a_split_terminal_survives_repainting_the_other_pane() {
    let (mut app, dir, _) = terminal_app("terminal-editor-rename");
    app.terminal.tabs.push(TermTab::new(2, app.terminal_size()));
    app.move_terminal_to_editor();
    let left = app.editor.active().unwrap().id;
    app.move_terminal_tab_to_editor(
        2,
        TabDrop::Split {
            pane: app.editor.panes.focused,
            axis: Axis::Row,
            before: false,
        },
    );
    let right = app.editor.active().unwrap().id;
    paint(&mut app);
    let tab = app.hits.tabs[0].tab;
    right_click(&mut app, (tab.x + tab.w / 2.0, tab.y + tab.h / 2.0));
    app.run_menu_command(MenuCommand::RenameTerminal);
    paint(&mut app);
    app.on_ime(winit::event::Ime::Commit("server".into()));
    app.finish_terminal_rename(true);
    let titles = [left, right].map(|id| app.editor.document(id).unwrap().title.as_deref());
    assert_eq!(titles, [Some("session"), Some("server")]);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn double_clicking_an_editor_terminal_tab_renames_it() {
    let (mut app, dir, _) = terminal_app("terminal-editor-double-click-rename");
    app.move_terminal_to_editor();
    paint(&mut app);
    let index = app.editor.active.unwrap();
    let tab = app
        .hits
        .tabs
        .iter()
        .find(|hit| hit.index == index)
        .unwrap()
        .tab;
    let at = (tab.x + tab.w / 2.0, tab.y + tab.h / 2.0);
    click(&mut app, at);
    app.on_mouse_down(MouseButton::Left);
    assert!(app.terminal.rename.is_none());
    app.on_mouse_up(MouseButton::Left);
    assert_eq!(app.focus, Focus::TerminalRename);
    assert!(app.terminal.rename.is_some());
    paint(&mut app);
    app.on_ime(winit::event::Ime::Commit("server".into()));
    app.finish_terminal_rename(true);
    assert_eq!(app.terminal.tab().unwrap().name, "server");
    assert_eq!(
        app.editor.active().unwrap().title.as_deref(),
        Some("server")
    );
    std::fs::remove_dir_all(dir).unwrap();
}
