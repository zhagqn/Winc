//! 终端与编辑器配合的测试：按住 ⌘ 的链接、在终端中打开、拖入路径、把选中的代码发送到终端，
//! 以及 shell 退出、伪终端断开与辅助进程退出之后的重启、关闭仍在运行的标签前的确认。

use super::*;
use super::{click, show_terminal};
use crate::app::terminal::{HeaderHit, TabEnd};

/// 未打开目录时，终端输出里的文件位置仍属于该终端连接的主机。
#[test]
fn standalone_ssh_links_resolve_on_the_terminal_host() {
    use crate::app::terminal::link::Target;
    let mut app = blank_app(false);
    show_terminal(&mut app, "src/main.rs:12:3 /opt/app.rs:4");
    let host = winc_backend::Target::new("terminal-links").unwrap();
    let tab = &mut app.terminal.tabs[0];
    tab.set_remote_target(Some(host.clone()));
    tab.cwd = winc_backend::virtual_path(&host, b"/home/me")
        .as_os_str()
        .as_encoded_bytes()
        .to_vec();
    let grid = app.terminal_grid();
    for (cell, file, line) in [(2., "/home/me/src/main.rs", 12), (20., "/opt/app.rs", 4)] {
        app.pointer.mouse = (grid.x + cell * app.metrics.terminal_cell, grid.y + 1.);
        app.update_terminal_link();
        let Target::File { path, line: at, .. } = &app.terminal.pointed.as_ref().unwrap().target
        else {
            panic!("expected a file link");
        };
        assert_eq!(*path, winc_backend::virtual_path(&host, file.as_bytes()));
        assert_eq!(*at, Some(line));
    }
}

/// 当前终端忙或没有显示时，预览中的命令不发送到其他主机上的空闲终端。
#[test]
fn preview_commands_stay_on_the_host_of_the_folder() {
    let mut app = blank_app(false);
    show_terminal(&mut app, "$ ");
    super::add_tab(&mut app, "zsh", "$ ");
    let host = winc_backend::Target::new("other-host").unwrap();
    app.terminal.tabs[1].set_remote_target(Some(host));
    app.terminal.tabs[0].process = "node".into();
    app.terminal.active = 0;
    app.run_shell_in_terminal("ls");
    assert_eq!(app.terminal.active, 0);
    assert_eq!(app.terminal.want.len(), 1);
    app.terminal.active = 1;
    app.terminal.primary.open = false;
    app.run_shell_in_terminal("ls");
    assert_eq!(app.terminal.want.len(), 2);
}

#[test]
fn exited_shells_and_a_crashed_helper_restart() {
    let dir = sample_folder("terminal-restart");
    let mut app = app_with(&dir.join("short.rs"), false);
    show_terminal(&mut app, "$ last screen");

    // 辅助进程没了：标签和最后一屏还在，标签栏上有「重新启动」。
    app.terminal_helper_gone();
    assert!(app.terminal.crashed);
    assert_eq!(app.terminal.tabs.len(), 1);
    app.terminal.tabs[0].cwd = b"/usr".to_vec();
    paint(&mut app);
    let button = app
        .hits
        .terminal
        .iter()
        .find(|(_, hit)| *hit == HeaderHit::Restart)
        .map(|(rect, _)| *rect)
        .expect("有重新启动按钮");
    click(&mut app, (button.x + 4.0, button.y + 4.0));
    // 每个标签在自己最后的目录里重开（测试里找不到辅助进程，停在等它的这一步）。
    assert!(!app.terminal.crashed);
    assert!(app.terminal.tabs.is_empty());
    assert_eq!(app.terminal.want, [b"/usr".to_vec()]);

    // shell 退出了：↩ 只重开这一个。
    app.terminal = Default::default();
    show_terminal(&mut app, "$ exit");
    app.terminal.tabs[0].ended = Some(TabEnd::Exited(1));
    app.terminal.tabs[0].cwd = b"/tmp".to_vec();
    app.terminal.tabs[0].name = "server".into();
    paint(&mut app);
    app.restart_terminal_tab();
    assert_eq!(app.terminal.want, [b"/tmp".to_vec()]);
    // 起的名字跟着等着重开的标签走。
    assert_eq!(
        app.terminal_session_with_tabs(&[]).unwrap().names,
        ["server"]
    );

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn terminal_splits_survive_project_restart_and_lazy_restore() {
    use winc_config::{Session, TerminalSession};
    use winc_editor::panes::Axis;

    let folder = Path::new("/tmp");
    let open = |session: &TerminalSession| {
        let mut app = blank_app(false);
        app.config.terminal_enabled = Some(true);
        app.attach_idle_helper();
        app.restore_terminal(session);
        app.relayout();
        app
    };
    let mut app = open(&TerminalSession {
        tabs: vec![folder.to_owned(); 3],
        names: vec!["before".into(), "left".into(), "after".into()],
        active: 1,
        open: true,
        ..TerminalSession::default()
    });
    app.split_terminal(None);
    app.terminal.tab_mut().unwrap().name = "upper".into();
    app.split_terminal(Some(Axis::Column));
    app.terminal.tab_mut().unwrap().name = "lower".into();
    app.focus_terminal_pane(1);
    app.drag_terminal_split(0, (420.0, 0.0));
    let lines = |app: &App| {
        app.terminal_pane_dividers()
            .into_iter()
            .map(|divider| divider.line)
            .collect::<Vec<_>>()
    };
    let expected = lines(&app);
    assert_eq!(expected.len(), 2);
    let mut state = State::default();
    state.set_session(Session {
        folder: folder.to_owned(),
        terminal: app.terminal_session_with_tabs(&[]),
        ..Session::default()
    });
    let state = State::parse(&state.to_json());
    let saved = state
        .session_for(folder)
        .unwrap()
        .terminal
        .as_ref()
        .unwrap();
    assert_eq!(saved.names, ["before", "left", "upper", "lower", "after"]);
    let mut reopened = open(saved);
    assert_eq!(reopened.terminal.tabs.len(), 3);
    assert_eq!(reopened.terminal.tab().unwrap().name, "upper");
    assert_eq!(reopened.terminal.tab().unwrap().pane_at(), 1);
    assert_eq!(lines(&reopened), expected);
    let round_trip = reopened.terminal_session_with_tabs(&[]).unwrap();
    assert_eq!(round_trip.names, saved.names);
    assert_eq!(round_trip.splits, saved.splits);
    reopened.terminal_helper_gone();
    reopened.attach_idle_helper();
    reopened.restart_terminal_tab();
    assert_eq!(
        reopened.terminal_session_with_tabs(&[]).unwrap(),
        round_trip
    );
    assert_eq!(lines(&reopened), expected);
    reopened.toggle_terminal_position();
    assert!(
        reopened
            .terminal_pane_dividers()
            .iter()
            .all(|divider| divider.column)
    );

    let mut hidden = round_trip;
    hidden.open = false;
    let waiting = open(&hidden);
    assert!(waiting.terminal.tabs.is_empty());
    assert_eq!(waiting.terminal_session_with_tabs(&[]), Some(hidden));
}

#[test]
fn partial_editor_split_keeps_all_shells() {
    let state = State::parse(
        r#"{"session":{"folder":"/tmp","files":[],"terminal":{
        "tabs":["/tmp","/tmp","/tmp"],"names":["one","two","three"],
        "groups":[{"tabs":3,"editor":{"pane":0,"tab":0,"active":true}}],
        "splits":[null,{"axis":"row","children":[{"share":1,"layout":true},{"share":1,"layout":false}]}]
    }}}"#,
    );
    let session = state.session_for(Path::new("/tmp")).unwrap();
    let mut app = blank_app(false);
    app.config.terminal_enabled = Some(true);
    app.attach_idle_helper();
    app.restore_terminal(session.terminal.as_ref().unwrap());
    app.relayout();
    let saved = app.terminal_session_with_tabs(&[]).unwrap();
    assert_eq!(saved.names, ["one", "two", "three"]);
    assert!(saved.groups[0].editor.is_some());
}

#[test]
fn split_tmux_sessions_stay_together_without_merging_adjacent_tabs() {
    use winc_editor::panes::Axis;

    let mut app = blank_app(false);
    app.config.terminal_tmux = Some(true);
    show_terminal(&mut app, "");
    let size = app.terminal_size();
    let pane = |id: u16| {
        let mut tab = TermTab::new(id, size);
        tab.tmux_session = Some(format!("winc-pane-{id}"));
        tab
    };
    let root = &mut app.terminal.tabs[0];
    root.insert_pane(pane(2), Some(Axis::Row));
    root.insert_pane(pane(3), Some(Axis::Row));
    root.rotate_pane(1);
    app.terminal.tabs.push(pane(4));
    app.terminal.active = 1;
    let saved = app.standalone_tmux_session(&[]).unwrap();
    assert_eq!(
        saved.tmux_sessions,
        ["winc-pane-2", "winc-pane-3", "winc-pane-4"]
    );
    let mut reopened = blank_app(false);
    reopened.config = app.config.clone();
    reopened.config.terminal_shell = Some("/bin/bash".into());
    reopened.attach_idle_helper();
    reopened.restore_terminal(&saved);
    reopened.relayout();
    assert_eq!(reopened.terminal.tabs.len(), 2);
    assert_eq!(reopened.terminal.active, 1);
    assert_eq!(reopened.terminal.tabs[0].pane_count(), 2);
    assert_eq!(reopened.terminal.tabs[0].pane_at(), 0);
    if terminal::tmux_installed() {
        assert_eq!(
            reopened
                .terminal_session_with_tabs(&[])
                .unwrap()
                .tmux_sessions,
            saved.tmux_sessions
        );
    }
}

#[test]
fn tmux_tabs_are_unique_across_windows_and_reuse_saved_sessions() {
    if !terminal::tmux_installed() {
        return;
    }
    let open = |session: &winc_config::TerminalSession, shell: &str| {
        let mut app = blank_app(false);
        app.config.terminal_enabled = Some(true);
        app.config.terminal_tmux = Some(true);
        app.config.terminal_shell = Some(shell.into());
        app.attach_idle_helper();
        app.restore_terminal(session);
        app.relayout();
        app.terminal_session_with_tabs(&[]).unwrap()
    };
    let saved = winc_config::TerminalSession {
        tabs: vec![PathBuf::from("/tmp"); 2],
        open: true,
        ..winc_config::TerminalSession::default()
    };
    let first = open(&saved, "/bin/bash");
    let second = open(&saved, "/bin/bash");
    assert!(
        first
            .tmux_sessions
            .iter()
            .all(|name| name.starts_with("winc-"))
    );
    assert_ne!(first.tmux_sessions[0], first.tmux_sessions[1]);
    assert_ne!(first.tmux_sessions[0], second.tmux_sessions[0]);
    assert_eq!(open(&first, "/bin/bash").tmux_sessions, first.tmux_sessions);
    assert_eq!(open(&first, "/bin/sh").tmux_sessions, ["", ""]);
}

#[test]
fn explicit_tmux_tab_close_forgets_both_nonlast_and_last_sessions() {
    use winc_pty::protocol::ToHelper;

    if !terminal::tmux_installed() {
        return;
    }
    let dir = sample_folder("terminal-tmux-reopen");
    let mut app = app_with(&dir.join("short.rs"), false);
    app.store.state_path = Some(dir.join("state.json"));
    app.config.terminal_enabled = Some(true);
    app.config.terminal_tmux = Some(true);
    app.config.terminal_shell = Some("/bin/zsh".into());
    let log = app.attach_recording_helper(&dir);
    app.click_terminal_button();
    app.new_terminal_tab_in(Vec::new());
    let first = app.terminal.tabs[0].id;
    let last = app.terminal.tabs[1].id;
    let original = app.terminal.tabs[1].tmux_session.clone().unwrap();
    assert!(app.window.session_due);
    app.record_session(false);
    app.close_terminal_tab(0);
    assert!(app.terminal.primary.open);
    assert_eq!(app.terminal.tab().unwrap().id, last);
    let sent = app.sent_to_helper(&log);
    assert!(sent.contains(&ToHelper::Stop { tab: first }));
    assert!(!sent.contains(&ToHelper::Stop { tab: last }));
    assert_eq!(
        app.terminal_session_with_tabs(&[]).unwrap().tmux_sessions,
        std::slice::from_ref(&original)
    );
    app.close_terminal_tab(0);
    assert!(!app.terminal.primary.open);
    assert!(!app.terminal_connected());
    let last_messages: Vec<_> = app
        .sent_to_helper(&log)
        .into_iter()
        .filter(|message| matches!(message, ToHelper::Stop { tab } | ToHelper::Close { tab } if *tab == last))
        .collect();
    assert_eq!(
        last_messages,
        [ToHelper::Stop { tab: last }, ToHelper::Close { tab: last }]
    );
    assert!(app.terminal.want.is_empty());
    assert!(app.terminal_session_with_tabs(&[]).is_none());
    app.prepare_exit();
    let state = State::load_from(&dir.join("state.json"));
    assert!(state.last_session().unwrap().terminal.is_none());
    let mut reopened = app_with(&dir.join("short.rs"), false);
    reopened.config = app.config.clone();
    reopened.state = state;
    let log = reopened.attach_recording_helper(&dir);
    reopened.restore_terminal_for_window();
    reopened.click_terminal_button();
    assert_eq!(reopened.terminal.tabs.len(), 1);
    let fresh = reopened
        .terminal
        .tab()
        .unwrap()
        .tmux_session
        .clone()
        .unwrap();
    assert_ne!(fresh, original);
    reopened.restart_terminal_tab();
    assert!(
        !reopened
            .sent_to_helper(&log)
            .iter()
            .any(|message| matches!(message, ToHelper::Stop { .. }))
    );
    assert_eq!(
        reopened.terminal.tab().unwrap().tmux_session.as_ref(),
        Some(&fresh)
    );
    reopened.terminal_message(FromHelper::Exited {
        tab: reopened.terminal.tab().unwrap().id,
        code: 0,
        signal: None,
    });
    assert!(reopened.terminal_session_with_tabs(&[]).is_none());
    drop((app, reopened));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tmux_preserves_both_project_tabs_across_quit_and_window_close() {
    if !terminal::tmux_installed() {
        return;
    }
    let dir = sample_folder("terminal-tmux-project");
    let path = dir.join("short.rs");
    let mut app = app_with(&path, false);
    let folder = app.session_key().unwrap();
    app.store.state_path = Some(dir.join("state.json"));
    app.config.terminal_enabled = Some(true);
    app.config.terminal_tmux = Some(true);
    app.config.terminal_shell = Some("/bin/bash".into());
    app.attach_idle_helper();
    app.click_terminal_button();
    app.new_terminal_tab_in(Vec::new());
    let sessions = |app: &App| app.terminal_session_with_tabs(&[]).unwrap().tmux_sessions;
    let original = sessions(&app);
    assert_eq!(original.len(), 2);
    assert_ne!(original[0], original[1]);
    app.ask_quit();
    assert!(app.closing.quit_requested);
    assert!(app.terminal_connected());
    app.prepare_exit();
    assert!(!app.terminal_connected());
    assert_eq!(sessions(&app), original);
    let mut reopened = app_with(&path, false);
    reopened.config = app.config.clone();
    reopened.state = State::load_from(&dir.join("state.json"));
    reopened.attach_idle_helper();
    reopened.restore_terminal_for_window();
    reopened.relayout();
    assert_eq!(reopened.terminal.tabs.len(), 2);
    assert_eq!(sessions(&reopened), original);
    if cfg!(target_os = "macos") {
        reopened.request_close_window();
        assert!(reopened.window.hidden);
        reopened.attach_idle_helper();
        reopened.open_folder_now(&folder);
        reopened.show_window();
        assert_eq!(reopened.terminal.tabs.len(), 2);
        assert_eq!(sessions(&reopened), original);
    }
    drop((app, reopened));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn standalone_tmux_restores_only_local_sessions_without_editor_files() {
    let mut app = blank_app(false);
    app.config.terminal_tmux = Some(true);
    show_terminal(&mut app, "");
    app.terminal.width = 552.0;
    app.terminal.height = 315.0;
    app.window.terminal_right = Some(true);
    app.terminal.tabs[0].tmux_session = Some("winc-local".into());
    add_tab(&mut app, "ssh", "");
    app.terminal.tabs[1].set_remote_target(Some(winc_backend::Target::new("devbox").unwrap()));
    let mut state = State::default();
    state.standalone = app.standalone_session(true);
    let mut reopened = blank_app(false);
    reopened.config = app.config.clone();
    reopened.state = State::parse(&state.to_json());
    reopened.restore_panel_sizes(true);
    assert!(reopened.terminal_right());
    assert_eq!(
        (reopened.terminal.width, reopened.terminal.height),
        (552.0, 315.0)
    );
    let saved = reopened.state.standalone.as_ref().unwrap();
    assert!(saved.tabs.is_empty());
    reopened.opening.standalone_terminal = saved.terminal.clone();
    reopened.restore_terminal_for_window();
    assert_eq!(reopened.terminal.want.len(), 1);
    assert_eq!(
        reopened.terminal.want_tmux_sessions[0].as_deref(),
        Some("winc-local")
    );
    app.config.terminal_restore_session = Some(false);
    assert!(app.standalone_session(true).is_none());
}

#[cfg(target_os = "macos")]
#[test]
fn standalone_tmux_survives_window_close_before_quit() {
    let mut app = blank_app(false);
    app.config.terminal_tmux = Some(true);
    show_terminal(&mut app, "");
    app.terminal.tabs[0].tmux_session = Some("winc-home".into());
    app.request_close_window();
    assert!(app.window.hidden);
    let saved = app.standalone_session(true).unwrap().terminal.unwrap();
    assert_eq!(saved.tmux_sessions, ["winc-home"]);
    app.reopen_window();
    assert_eq!(
        app.terminal.want_tmux_sessions[0].as_deref(),
        Some("winc-home")
    );
}

#[test]
fn showing_a_window_waits_for_project_terminal_restore() {
    let dir = sample_folder("terminal-window-restore");
    let mut app = app_with(&dir.join("short.rs"), false);
    app.config.terminal_enabled = Some(true);
    app.terminal.primary.open = true;
    app.window.hidden = true;
    app.disk.restoring = Some(dir.clone());
    app.opening.standalone_terminal = Some(winc_config::TerminalSession::default());
    app.show_window();
    assert!(app.opening.standalone_terminal.is_none());
    assert!(app.terminal.want.is_empty());
    app.disk.restoring = None;
    app.switch_terminal(Some(&winc_config::TerminalSession {
        tabs: vec![dir.clone(); 2],
        tmux_sessions: vec!["winc-first".into(), "winc-second".into()],
        ..winc_config::TerminalSession::default()
    }));
    assert_eq!(app.terminal.want.len(), 2);
    assert_eq!(
        app.terminal.want_tmux_sessions[1].as_deref(),
        Some("winc-second")
    );
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn terminal_tabs_come_back_with_the_folder() {
    use super::add_tab;

    let dir = sample_folder("terminal-session");
    let mut app = app_with(&dir.join("short.rs"), false);
    show_terminal(&mut app, "$ ");
    add_tab(&mut app, "zsh", "$ ");
    app.terminal.tabs[0].cwd = b"/tmp/a".to_vec();
    app.terminal.tabs[1].cwd = b"/tmp/b".to_vec();
    app.terminal.tabs[1].name = "server".into();
    app.terminal.active = 1;
    app.remember_session();
    let root = app.editor.root().unwrap().to_path_buf();
    let session = app.state.session_for(&root).unwrap();
    let saved = session.terminal.clone().unwrap();
    assert_eq!(saved.tabs, [Path::new("/tmp/a"), Path::new("/tmp/b")]);
    assert_eq!((saved.active, saved.open), (1, true));
    assert_eq!(saved.names, ["", "server"]);

    // 重新打开该目录：两个标签在各自的目录中重开，仍显示第二个。
    let mut app = blank_app(false);
    app.config.terminal_enabled = Some(true);
    app.attach_idle_helper();
    app.restore_terminal(&saved);
    assert_eq!(app.terminal.want, [b"/tmp/a".to_vec(), b"/tmp/b".to_vec()]);
    assert!(app.terminal.primary.open);
    app.relayout();
    assert_eq!(app.terminal.tabs.len(), 2);
    assert_eq!(app.terminal.active, 1);
    assert_eq!(app.terminal.tabs[1].label(), "server");
    // 终端里已经有标签了：不再加。
    app.restore_terminal(&saved);
    assert!(app.terminal.want.is_empty());

    // 上次面板保存：等打开面板时才建，也不多开一个空的。
    let mut app = blank_app(false);
    app.config.terminal_enabled = Some(true);
    app.attach_idle_helper();
    app.restore_terminal(&winc_config::TerminalSession {
        open: false,
        ..saved.clone()
    });
    assert!(!app.terminal.primary.open && app.terminal.tabs.is_empty());
    app.toggle_terminal();
    app.relayout();
    assert_eq!(app.terminal.tabs.len(), 2);

    // 面板保存时按 ⌘T（或「在终端中打开」）：恢复的两个标签仍然创建，新的加在后面。
    let mut app = blank_app(false);
    app.config.terminal_enabled = Some(true);
    app.attach_idle_helper();
    app.restore_terminal(&winc_config::TerminalSession {
        open: false,
        ..saved.clone()
    });
    app.new_terminal_tab_in(b"/tmp/c".to_vec());
    app.relayout();
    assert_eq!(app.terminal.tabs.len(), 3);
    assert_eq!(app.terminal.tabs[1].label(), "server");
    assert_eq!(app.terminal.active, 2, "看的是新建的那一个");

    // 辅助进程崩了、重新开始：还看着原来看的那一个；正在改的名字定下来，跟着重开的标签走。
    app.activate_terminal_tab(1);
    let mut field = crate::field::TextField::default();
    field.set_text("web");
    app.terminal.rename = Some((app.terminal.tabs[1].id, field));
    app.focus = Focus::TerminalRename;
    app.terminal_helper_gone();
    app.attach_idle_helper();
    app.restart_terminal_tab();
    assert_eq!(app.terminal.tabs.len(), 3);
    assert_eq!(app.terminal.active, 1);
    assert_eq!(app.terminal.tabs[1].label(), "web");
    assert!(app.terminal.rename.is_none());
    assert_eq!(app.focus, Focus::Terminal);

    // 终端模块关着时不恢复。
    let mut app = blank_app(false);
    app.restore_terminal(&saved);
    assert!(app.terminal.want.is_empty());

    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_enter_after_pasted_python_code_is_sent_once_it_is_due() {
    let dir = sample_folder("terminal-held-input");
    let mut app = app_with(&dir.join("short.rs"), false);
    show_terminal(&mut app, "\x1b[?2004h>>> ");
    let log = app.attach_recording_helper(&dir);

    let start = Instant::now();
    app.run_in_terminal("x = 1", true);
    let due = app.terminal_held_input_tick(start).unwrap();
    assert_eq!(app.input_sent_to(&log, 1), b"\x1b[200~x = 1\x1b[201~");
    assert_eq!(app.terminal_held_input_tick(due), None);
    assert_eq!(app.input_sent_to(&log, 1), b"\x1b[200~x = 1\x1b[201~\r");

    // 到期前若向同一终端继续写入输入，先冲刷待写入的回车以保持顺序。
    app.run_in_terminal("y = 2", true);
    app.terminal_input(b"z\r".to_vec());
    assert_eq!(
        app.input_sent_to(&log, 1),
        b"\x1b[200~x = 1\x1b[201~\r\x1b[200~y = 2\x1b[201~\rz\r"
    );

    std::fs::remove_dir_all(&dir).unwrap();
}
