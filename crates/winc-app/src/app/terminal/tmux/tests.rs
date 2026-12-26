use super::*;
use std::process::Command;

#[test]
fn tmux_close_checks_every_foreground_command_instead_of_titles() {
    struct Server<'path>(&'path std::path::Path);
    impl Drop for Server<'_> {
        fn drop(&mut self) {
            let _ = Command::new(self.0).arg("kill-server").output();
        }
    }

    let Some(bin) = tmux_path() else { return };
    let dir = tempfile::tempdir().unwrap();
    let wrapper = dir.path().join("tmux");
    let binary = winc_pty::scripts::single_quoted(bin.to_str().unwrap());
    winc_backend::testing::write_script(
        &wrapper,
        &format!("#!/bin/sh\nexec {binary} -f /dev/null -S \"$0.sock\" \"$@\"\n"),
    );
    let server = Server(&wrapper);
    let run = |args: &[&str]| {
        let output = Command::new(&wrapper).args(args).output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    let check = || {
        busy_in_session(
            Some(&wrapper),
            "winc-test",
            Instant::now() + Duration::from_secs(1),
        )
    };
    run(&["new-session", "-d", "-s", "winc-test", "/bin/sh", "-i"]);
    run(&["select-pane", "-t", "=winc-test:", "-T", "codex"]);
    let idle = check();
    let expired = busy_in_session(Some(&wrapper), "winc-test", Instant::now());
    run(&["new-window", "-d", "-t", "=winc-test:1", "sleep", "30"]);
    run(&["select-pane", "-t", "=winc-test:1", "-T", "zsh"]);
    let busy = check();
    drop(server);
    assert_eq!(idle, None);
    assert_eq!(expired.as_deref(), Some("tmux"));
    assert_eq!(busy.as_deref(), Some("sleep"));
    assert_eq!(check().as_deref(), Some("tmux"));
}

#[test]
fn a_late_close_check_does_not_close_a_reused_terminal_id() {
    let mut app = App::for_test(
        winc_editor::Editor::default(),
        winc_config::Config::default(),
    );
    let mut tab = TermTab::new(1, app.terminal_size());
    tab.instance = 2;
    tab.tmux_session = Some("winc-new".into());
    app.terminal.tabs.push(tab);
    app.tmux_close_checked(TmuxClose::Panel(1, true), &[1], None);
    assert_eq!(app.terminal.tab().unwrap().instance, 2);
}
