//! 终端面板的测试：与编辑区分配空间、焦点、拖动改高度、终端里生效的快捷键、多个标签、翻回滚、
//! 选字和复制、查找、绘制结果，以及（手动运行的）连上真实的辅助进程执行命令。

mod editor;
mod groups;
mod outputs;
mod run;
mod tabs;

use super::*;
use crate::app::terminal::{self, TermTab};
use winc_pty::protocol::FromHelper;

/// 本地仿真按开启 shell 集成处理时，集成脚本在 OSC 133 标记中带回的随机数。
///
/// 取 16 位十六进制字符：协议要求命令行带回集成脚本启动时收到的值，长度不影响解析，用固定值即可。
const NONCE: &str = "0123456789abcdef";

/// 打开终端面板，屏幕内容是本地终端仿真读入 `bytes` 之后的结果（不启动辅助进程）。
pub(super) fn show_terminal(app: &mut App, bytes: &str) -> winc_pty::Terminal {
    app.config.terminal_enabled = Some(true);
    app.terminal.primary.open = true;
    app.terminal.height = terminal::DEFAULT_HEIGHT;
    app.relayout();
    let term = add_tab(app, "zsh", bytes);
    app.focus = Focus::Terminal;
    term
}

/// 新开一个本地仿真的标签并切换到它，返回该仿真。
///
/// 测试用返回的仿真响应取历史行的请求，见 [`serve`]。
pub(super) fn add_tab(app: &mut App, process: &str, bytes: &str) -> winc_pty::Terminal {
    let size = app.terminal_size();
    let mut term = winc_pty::Terminal::new(usize::from(size.cols), usize::from(size.rows), 1000);
    term.resize(size);
    term.set_nonce(NONCE.into());
    term.feed(bytes.as_bytes());
    let id = app.terminal.tabs.len() as u16 + 1;
    let mut tab = TermTab::new(id, size);
    for event in term.take_events() {
        if let winc_pty::protocol::Event::Graphics(gfx) = event {
            tab.images.apply(gfx);
        }
    }
    tab.apply(term.take_frame().unwrap());
    tab.process = process.into();
    app.terminal.tabs.push(tab);
    app.terminal.active = app.terminal.tabs.len() - 1;
    term
}

pub(super) use super::click;

#[test]
fn terminal_more_positions_only_change_the_current_window() {
    let mut app = blank_app(true);
    let mut other = blank_app(true);
    app.terminal.width = 540.0;
    show_terminal(&mut app, "$ ");
    show_terminal(&mut other, "$ ");
    let defaults = app.config.clone();
    let revision = app.store.config_rev;
    let open_more = |app: &mut App| {
        paint(app);
        app.open_terminal_more_menu();
        assert!(matches!(
            app.overlays.context_menu.as_ref().map(|menu| &menu.target),
            Some(MenuTarget::TerminalMore(..))
        ));
    };

    for right in [true, false] {
        open_more(&mut app);
        app.run_menu_command(MenuCommand::TerminalPosition(right));
        assert_eq!(app.terminal_right(), right);
        assert_eq!(app.store.config_rev, revision);
        open_more(&mut app);
        assert!(app.menu_checked(MenuCommand::TerminalPosition(right)));
        app.run_menu_command(MenuCommand::TerminalTabPosition(right));
        assert_eq!(app.terminal_vertical_mode(), right);
        assert_eq!(app.terminal_tab_list().is_some(), right);
        assert_eq!(app.store.config_rev, revision);
        assert_eq!(app.config, defaults);
        open_more(&mut app);
        assert!(app.menu_checked(MenuCommand::TerminalTabPosition(right)));
        app.run_menu_command(MenuCommand::TerminalPosition(right));
        assert_eq!(app.terminal_right(), right);
        assert!(!other.terminal_right() && !other.terminal_vertical_mode());
    }

    for (target, command) in [
        (
            MenuTarget::TerminalPosition,
            MenuCommand::TerminalPosition(true),
        ),
        (
            MenuTarget::TerminalTabPosition,
            MenuCommand::TerminalTabPosition(true),
        ),
    ] {
        app.open_context_menu(target.clone(), (0.0, 0.0));
        app.run_menu_command(command);
        app.open_context_menu(target, (0.0, 0.0));
        assert!(app.menu_checked(command));
        other.apply_saved_config(app.config.clone());
    }
    assert!(!app.terminal_right() && !app.terminal_vertical_mode());
    assert!(other.terminal_right() && other.terminal_vertical_mode());
}

#[test]
fn panel_sizes_and_terminal_position_stay_in_their_window() {
    let dir = sample_folder("window-panel-sizes");
    let open = || {
        let mut app = app_with(&dir.join("short.rs"), true);
        app.frame.renderer = Some(offscreen(&app, (1440.0, 960.0), SCALE));
        show_terminal(&mut app, "$ ");
        app
    };
    let mut app = open();
    let mut other = open();
    let initial = (other.layout.sidebar, other.layout.terminal);
    let resize = |app: &mut App, rect: Rect, dx: f32, dy: f32| {
        let (x, y) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
        app.on_mouse_move(x, y);
        app.on_mouse_down(MouseButton::Left);
        app.on_mouse_move(x + dx, y + dy);
        app.on_mouse_up(MouseButton::Left);
    };
    let splitter = app.layout.splitter;
    resize(&mut app, splitter, 50.0, 0.0);
    let bottom = app.layout.terminal_divider;
    resize(&mut app, bottom, 0.0, -60.0);
    let local = (app.layout.sidebar, app.layout.terminal);
    assert!(local.0.w > initial.0.w && local.1.h > initial.1.h);
    app.toggle_terminal_position();
    assert!(app.terminal_right());
    assert!(!other.terminal_right());
    assert_eq!(app.config.terminal_right, other.config.terminal_right);
    let right = app.layout.terminal_divider;
    let width = app.layout.terminal.w;
    resize(&mut app, right, -40.0, 0.0);
    assert!(app.layout.terminal.w > width);
    let adjusted = (app.terminal.height, app.terminal.width);
    let saved = State::parse(&app.state.to_json());
    let mut restored = app_with(&dir.join("short.rs"), true);
    restored.state = saved;
    restored.restore_panel_sizes(false);
    assert_eq!(
        (restored.terminal.height, restored.terminal.width),
        adjusted
    );
    assert!(restored.terminal_right());
    restored.close_folder();
    let fresh = sample_folder("window-panel-fresh");
    restored.open_folder_now(&fresh);
    assert_eq!(
        (restored.terminal.height, restored.terminal.width),
        (0.0, 0.0)
    );
    assert!(!restored.terminal_right());
    restored.close_folder();
    restored.open_folder_now(&dir);
    assert_eq!(
        (restored.terminal.height, restored.terminal.width),
        adjusted
    );
    assert!(restored.terminal_right());
    drop(restored);
    std::fs::remove_dir_all(fresh).unwrap();
    app.toggle_terminal_position();
    assert_eq!((app.layout.sidebar, app.layout.terminal), local);
    let mut shared = app.state.clone();
    shared.panel_width = Some(410.0);
    shared.panel_sizes.terminal_height = 420.0;
    shared.panel_sizes.terminal_width = 660.0;
    app.state_stored(app.store.state_requests, shared.clone(), None);
    other.state_stored(other.store.state_requests, shared, None);
    app.relayout();
    other.relayout();
    assert_eq!((app.layout.sidebar, app.layout.terminal), local);
    assert_eq!((other.layout.sidebar, other.layout.terminal), initial);
    let mut defaults = app.config.clone();
    defaults.terminal_right = Some(true);
    app.apply_saved_config(defaults.clone());
    other.apply_saved_config(defaults);
    assert!(!app.terminal_right());
    assert!(other.terminal_right());
    drop((app, other));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn full_width_bottom_terminal_keeps_the_editor_and_sidebar_above_it() {
    let dir = sample_folder("full-width-terminal");
    let mut app = app_with(&dir.join("short.rs"), true);
    app.frame.renderer = Some(offscreen(&app, (1024.0, 1220.0), SCALE));
    let _term = show_terminal(&mut app, "$ ");
    let sidebar = app.layout.sidebar;
    let original = app.layout.terminal;
    let columns = app.terminal_size().cols;
    assert!(app.sidebar_open());
    assert_eq!(original.x, app.layout.editor.x);

    let mut other = app_with(&dir.join("short.rs"), true);
    other.frame.renderer = Some(offscreen(&other, (1024.0, 1220.0), SCALE));
    show_terminal(&mut other, "$ ");
    let saved_config = app.config.clone();
    let id = app.terminal.tabs[0].id;
    let command = MenuCommand::TerminalFullWidth;
    app.open_context_menu(MenuTarget::TerminalTab(id, false), (original.x, original.y));
    assert_eq!(app.menu_check(command), Some(false));
    app.run_menu_command(command);
    assert_eq!(app.menu_check(command), Some(true));
    assert_eq!(app.config, saved_config);
    other.relayout();
    assert_eq!(other.menu_check(command), Some(false));
    assert_eq!(other.layout.terminal, original);
    let wide = app.layout.terminal;
    let mut defaults = saved_config;
    defaults.terminal_full_width = Some(true);
    other.apply_saved_config(defaults.clone());
    assert_eq!(other.layout.terminal, wide);
    app.apply_saved_config(defaults.clone());
    paint(&mut app);
    let button = app
        .hits
        .terminal
        .iter()
        .find_map(|&(rect, hit)| (hit == terminal::HeaderHit::FullWidth).then_some(rect))
        .expect("底部终端通栏按钮");
    click(
        &mut app,
        (button.x + button.w / 2.0, button.y + button.h / 2.0),
    );
    assert_eq!(app.menu_check(command), Some(false));
    assert_eq!(app.layout.terminal, original);
    assert_eq!(app.config, defaults);
    assert_eq!(other.layout.terminal, wide);
    drop(other);
    app.toggle_terminal_full_width();
    assert_eq!(wide.x, winc_theme::ISLAND_MARGIN);
    assert_eq!(
        wide.right(),
        app.layout.window.right() - winc_theme::ISLAND_MARGIN
    );
    assert_eq!(wide.y, original.y);
    assert_eq!(wide.bottom(), original.bottom());
    assert!(app.terminal_size().cols > columns);
    assert!(app.layout.tree.bottom() < wide.y);
    assert!(app.layout.sidebar.bottom() < wide.y);
    assert!(app.layout.splitter.bottom() < wide.y);
    assert!(app.layout.editor.h > 0.0 && app.layout.editor.bottom() < wide.y);
    assert_eq!(app.layout.terminal_divider.w, wide.w);
    assert!(app.editor.active().is_some());

    app.terminal.other.open = true;
    app.relayout();
    assert_eq!(app.layout.terminal, wide);
    assert!(app.layout.other_terminal.w > 0.0);
    assert!(app.layout.other_terminal.bottom() < wide.y);

    app.terminal.primary.maximized = true;
    app.relayout();
    assert_eq!(app.layout.sidebar, sidebar);
    assert_eq!(app.layout.terminal.x, original.x);
    assert_eq!(app.layout.editor.w, 0.0);

    app.terminal.primary.maximized = false;
    app.terminal.primary.open = false;
    app.relayout();
    assert_eq!(app.layout.sidebar, sidebar);
    assert_eq!(app.layout.terminal, Rect::default());
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

/// 回归：远端主机的集成脚本和 shell 列表尚未准备完时恢复终端标签。
#[cfg(unix)]
#[test]
fn restored_remote_tabs_wait_for_the_shell_setup() {
    use super::remote::{loopback_connection, remote_test};
    use crate::app::remote;
    use std::os::unix::ffi::OsStrExt;
    use std::time::Duration;
    use winc_pty::protocol::ToHelper;
    let _connections = remote_test();
    let dir = sample_folder("terminal-remote-setup");
    let mut app = app_with(&dir.join("short.rs"), true);
    app.config.terminal_enabled = Some(true);
    app.terminal.primary.open = true;
    app.terminal.height = terminal::DEFAULT_HEIGHT;
    let log = app.attach_recording_helper(&dir);
    let started = |app: &App| -> Vec<String> {
        let sent = app.sent_to_helper(&log);
        let commands = sent.iter().filter_map(|m| match m {
            ToHelper::Spawn { args, .. } => args.last(),
            _ => None,
        });
        commands
            .map(|command| String::from_utf8_lossy(command).into_owned())
            .collect()
    };
    let restore = |app: &mut App, target: &winc_backend::Target, shell: &str| {
        let folder = winc_backend::virtual_path(target, b"/srv");
        app.terminal
            .want
            .push(folder.as_os_str().as_bytes().to_vec());
        app.terminal.want_shells = vec![Some(shell.to_owned())];
        let setup = remote::Setup::begin(target, None);
        app.relayout();
        setup
    };

    // 关闭集成时只探测 shell。开启后首次新建终端才写脚本。
    let host = winc_backend::Target::new("me@setup-host").unwrap();
    let root = dir.join("custom server");
    let (tx, rx) = std::sync::mpsc::channel();
    let done = Box::new(move || tx.send(()).unwrap());
    remote::Setup::begin(&host, Some(done)).start(
        loopback_connection(),
        root.to_str().unwrap().into(),
        false,
    );
    rx.recv_timeout(Duration::from_secs(10)).unwrap();
    assert!(!root.exists());
    let shell = remote::shells(&host)
        .into_iter()
        .next()
        .expect("检测到登录 shell")
        .command;
    let setup = restore(&mut app, &host, &shell);
    assert!(started(&app).is_empty());
    assert_eq!(app.terminal_awaited_host().as_ref(), Some(&host));
    drop(setup);
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while remote::shell_pending(&host) && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(app.terminal_awaited_host().is_none());
    assert!(root.join("shell/wsl.sh").is_file());
    app.relayout();
    let commands = started(&app);
    assert_eq!(commands.len(), 1);
    assert!(
        commands[0].contains(root.join("shell").to_str().unwrap()),
        "{commands:?}"
    );
    assert!(commands[0].contains(&shell), "{commands:?}");
    assert_eq!(app.terminal.tab().unwrap().shell.as_ref(), Some(&shell));
    winc_backend::remote::disconnect(&host);

    let failed = winc_backend::Target::new("me@setup-failed").unwrap();
    let setup = restore(&mut app, &failed, &shell);
    assert_eq!(started(&app).len(), 1);
    drop(setup);
    app.relayout();
    assert_eq!(
        started(&app)[1],
        "cd '/srv' && exec env 'COLORTERM=truecolor' $SHELL -l"
    );
    drop(app);
    std::fs::remove_dir_all(dir).unwrap();
}

/// 回归 #2825：终端内 TUI 开启鼠标上报时，连续按住 Shift 拖选每次都应从新起点建立选区，
/// 而不是沿用上一次的起点；普通 shell 下 Shift 单击仍照常扩展已有选区。
#[test]
fn shift_drag_starts_fresh_selection_when_tui_reports_mouse() {
    use winc_pty::protocol::{Modes, Size};
    use winit::event::MouseButton;
    use winit::keyboard::ModifiersState;

    let dir = sample_folder("term-shift-mouse");
    let mut app = app_with(&dir, false);
    app.terminal.primary.open = true;
    app.relayout();
    let mut term = winc_pty::Terminal::new(80, 10, 0);
    term.feed(b"alpha beta gamma delta epsilon\r\nsecond line here\r\n");
    let frame = term.take_frame().unwrap();
    let mut tab = crate::app::terminal::TermTab::new(
        1,
        Size {
            cols: frame.cols,
            rows: frame.rows,
            ..Default::default()
        },
    );
    tab.apply(frame);
    tab.modes = Modes(Modes::MOUSE_MOTION);
    app.terminal.tabs.push(tab);
    app.terminal.active = 0;
    app.relayout();

    let (_, origin_y) = app.terminal_origin();
    let origin_x = app.terminal_grid().x;
    let cell = app.metrics.terminal_cell;
    let lh = app.fonts.terminal_line_height;
    let pos = |col: usize, row: usize| {
        (
            origin_x + (col as f32 + 0.25) * cell,
            origin_y + (row as f32 + 0.5) * lh,
        )
    };

    app.pointer.modifiers = ModifiersState::SHIFT;
    // 第一次 Shift 拖选：第 0 行 col 0 -> col 5。
    let (ax, ay) = pos(0, 0);
    let (a_end_x, a_end_y) = pos(5, 0);
    app.terminal_mouse_down(ax, ay, MouseButton::Left);
    app.terminal_mouse_drag(a_end_x, a_end_y);
    let first = app.terminal.tab().unwrap().selection.unwrap();
    assert_eq!(first.anchor.line, 0);
    assert_eq!(first.anchor.col, 0);

    // 第二次 Shift 拖选：第 1 行 col 7 -> col 12，TUI 鼠标上报开启时起点必须是新位置而非 (0, 0)。
    let (bx, by) = pos(7, 1);
    let (b_end_x, b_end_y) = pos(12, 1);
    app.terminal_mouse_down(bx, by, MouseButton::Left);
    app.terminal_mouse_drag(b_end_x, b_end_y);
    let second = app.terminal.tab().unwrap().selection.unwrap();
    assert_eq!(
        second.anchor.line, 1,
        "TUI 鼠标上报模式下 Shift 拖选不应沿用旧起点"
    );
    assert!(second.anchor.col >= 7);

    // 关闭鼠标上报后，普通 shell 中 Shift 单击仍扩展已有选区。
    app.terminal.tab_mut().unwrap().modes = Modes::default();
    let (cx, cy) = pos(15, 1);
    app.terminal_mouse_down(cx, cy, MouseButton::Left);
    let extended = app.terminal.tab().unwrap().selection.unwrap();
    assert_eq!(extended.anchor, second.anchor);
    assert!(extended.head.col >= 15);

    std::fs::remove_dir_all(dir).unwrap();
}

/// 回归 #2813：终端链接指向工作区内目录时在文件树定位，指向工作区外目录时打开为文件夹。
#[test]
fn terminal_directory_links_reveal_in_workspace_and_open_outside() {
    let dir = sample_folder("term-dir-link");
    let inside = dir.join("sub");
    let outside = sample_folder("term-dir-link-outside");
    std::fs::create_dir_all(&inside).unwrap();
    let mut app = app_with(&dir, false);
    app.panels.sidebar.visible = false;

    app.open_terminal_resolved(inside.clone(), true);
    assert!(app.panels.sidebar.visible, "工作区内目录应展开侧栏文件树");
    assert_eq!(
        app.editor.workspace.as_ref().and_then(|w| w.current_path()),
        Some(winc_editor::canonical_path(&inside).as_path())
    );

    app.open_terminal_resolved(outside.clone(), true);
    assert_eq!(
        app.editor.root(),
        Some(winc_editor::canonical_path(&outside).as_path()),
        "工作区外目录应作为文件夹打开"
    );

    std::fs::remove_dir_all(dir).unwrap();
    std::fs::remove_dir_all(outside).unwrap();
}
