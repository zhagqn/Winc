use super::*;
use winc_editor::shell::{Cancel, capture_head};

#[cfg(all(test, unix))]
mod tests;

#[derive(Debug)]
pub enum TmuxClose {
    Panel(u16, bool),
    Editor(winc_editor::panes::PaneId, Vec<winc_editor::DocumentId>),
}

impl TmuxClose {
    pub(super) fn panes<'app>(&self, app: &'app App) -> Vec<&'app TermTab> {
        let terminal = &app.terminal;
        match self {
            Self::Panel(id, whole) => terminal
                .all_tabs()
                .find(|tab| tab.panes().any(|pane| pane.id == *id))
                .into_iter()
                .flat_map(TermTab::panes)
                .filter(|pane| *whole || pane.id == *id)
                .collect(),
            Self::Editor(pane, ids) => ids
                .iter()
                .filter_map(|&id| {
                    let group = app.editor_terminal_group(id)?;
                    (!App::tab_survives(&app.editor, *pane, id)).then_some(group)
                })
                .flat_map(|group| terminal.group_tabs(group))
                .flat_map(TermTab::panes)
                .collect(),
        }
    }
}

fn busy_in_session(
    bin: Option<&std::path::Path>,
    session: &str,
    deadline: Instant,
) -> Option<String> {
    let unknown = || Some("tmux".to_owned());
    let Some(bin) = bin else { return unknown() };
    let mut command = std::process::Command::new(bin);
    command.args([
        "list-panes",
        "-s",
        "-t",
        &format!("={session}"),
        "-F",
        "#{pane_current_command}",
    ]);
    let Ok(output) = capture_head(
        &mut command,
        Vec::new(),
        deadline,
        &Cancel::default(),
        16 * 1024,
        None,
    ) else {
        return unknown();
    };
    if output.code != Some(0)
        || output.timed_out
        || output.stdout.truncated
        || output.stdout.bytes.is_empty()
    {
        return unknown();
    }
    let Ok(commands) = std::str::from_utf8(&output.stdout.bytes) else {
        return unknown();
    };
    commands.lines().find_map(|process| {
        if process.trim_start_matches('-').trim().is_empty() {
            unknown()
        } else {
            TermTab::busy_process(process).map(str::to_owned)
        }
    })
}

impl App {
    pub(super) fn request_terminal_close(&mut self, id: u16, whole: bool) {
        let target = TmuxClose::Panel(id, whole);
        let panes = target.panes(self);
        let busy = panes.iter().find_map(|pane| pane.busy()).map(str::to_owned);
        if busy.is_none() && self.check_tmux_close(target, &panes) {
            return;
        }
        self.confirm_terminal_close(id, busy, whole);
    }

    pub(super) fn check_tmux_close(&self, target: TmuxClose, panes: &[&TermTab]) -> bool {
        if self.window.handle.is_none() || self.config.terminal_confirm_close == Some(false) {
            return false;
        }
        let Some(proxy) = self.link.proxy.clone() else {
            return false;
        };
        let sessions: Vec<_> = panes
            .iter()
            .filter(|tab| tab.ended.is_none())
            .filter_map(|tab| Some((tab.tmux_bin.clone(), tab.tmux_session.clone()?)))
            .collect();
        if sessions.is_empty() {
            return false;
        }
        let instances = panes.iter().map(|pane| pane.instance).collect();
        winc_editor::background::spawn_blocking(move || {
            let deadline = Instant::now() + Duration::from_secs(1);
            let busy = sessions
                .iter()
                .find_map(|(bin, session)| busy_in_session(bin.as_deref(), session, deadline));
            let _ = proxy.send_event(UserEvent::TmuxChecked(target, instances, busy));
        });
        true
    }

    pub(in crate::app) fn tmux_close_checked(
        &mut self,
        target: TmuxClose,
        instances: &[u64],
        busy: Option<String>,
    ) {
        let panes = target.panes(self);
        if !panes
            .iter()
            .map(|pane| pane.instance)
            .eq(instances.iter().copied())
        {
            return;
        }
        match target {
            TmuxClose::Panel(id, whole) => {
                let busy =
                    busy.or_else(|| panes.into_iter().find_map(TermTab::busy).map(str::to_owned));
                self.confirm_terminal_close(id, busy, whole);
            }
            TmuxClose::Editor(pane, ids) => {
                let request = CloseRequest::Tabs(pane, ids);
                if !self.confirm_terminal_quit_with(request.clone(), busy.as_deref()) {
                    self.request_close(request);
                }
            }
        }
    }
}
