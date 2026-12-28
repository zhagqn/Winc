//! 终端现场：保存工作目录、标签位置、面板状态和最近输出的文件名，恢复时重新启动 shell。

use super::split_layout::PaneLayout;
use super::*;
use winc_config::{Session, TerminalEditor};
use winc_editor::DocumentId;

/// 现场里的一个 shell：工作目录、名字、从菜单选的 shell 和保存最近输出的文件名（空的是没有）。
#[derive(Clone)]
struct SavedShell {
    cwd: PathBuf,
    name: String,
    shell: Option<String>,
    output: String,
    tmux_session: Option<String>,
    split: Option<TerminalLayout>,
}

impl PaneLayout {
    fn saved(&self, focused: u16, skipped: &[u16]) -> Option<TerminalLayout> {
        match self {
            Self::Pane(id) => (!skipped.contains(id)).then_some(TerminalLayout::Pane {
                active: *id == focused,
            }),
            Self::Split { axis, children } => {
                let mut children: Vec<_> = children
                    .iter()
                    .filter_map(|(share, child)| Some((*share, child.saved(focused, skipped)?)))
                    .collect();
                match children.len() {
                    0 => None,
                    1 => Some(children.remove(0).1),
                    _ => Some(TerminalLayout::Split {
                        column: axis.map(|axis| axis == Axis::Column),
                        children,
                    }),
                }
            }
        }
    }

    fn restored(
        layout: &TerminalLayout,
        panes: &[TermTab],
        next: &mut usize,
        focused: &mut usize,
    ) -> Self {
        match layout {
            TerminalLayout::Pane { active } => {
                if *active {
                    *focused = *next;
                }
                let id = panes[*next].id;
                *next += 1;
                Self::Pane(id)
            }
            TerminalLayout::Split { column, children } => Self::Split {
                axis: column.map(|column| if column { Axis::Column } else { Axis::Row }),
                children: children
                    .iter()
                    .map(|(share, child)| (*share, Self::restored(child, panes, next, focused)))
                    .collect(),
            },
        }
    }
}

impl TermTab {
    pub(super) fn saved_split(&self, tmux_only: bool) -> Option<TerminalLayout> {
        let split = self.split.as_ref()?;
        let skipped: Vec<_> = self
            .panes()
            .filter(|pane| !pane.restore_shell(tmux_only))
            .map(|pane| pane.id)
            .collect();
        split
            .layout
            .saved(self.id, &skipped)
            .filter(|layout| matches!(layout, TerminalLayout::Split { .. }))
    }

    fn restore_shell(&self, tmux_only: bool) -> bool {
        self.run.is_none() && (!tmux_only || self.tmux_session.is_some())
    }

    pub(super) fn from_split(mut panes: Vec<TermTab>, layout: &TerminalLayout) -> Self {
        let mut at = 0;
        let layout = PaneLayout::restored(layout, &panes, &mut 0, &mut at);
        let mut tab = panes.remove(at);
        tab.split = Some(Box::new(TermSplit {
            others: panes,
            at,
            layout,
        }));
        tab
    }
}

impl App {
    /// `slots` 只包括会保存的文件和备份；终端位置不计算临时输出和无备份的新文件。
    pub(in crate::app) fn terminal_session_with_tabs(
        &self,
        slots: &[(DocumentId, usize)],
    ) -> Option<TerminalSession> {
        self.collect_terminal_session(slots, false)
    }

    pub(in crate::app) fn standalone_tmux_session(
        &self,
        slots: &[(DocumentId, usize)],
    ) -> Option<TerminalSession> {
        if !self.terminal_enabled()
            || self.config.terminal_tmux != Some(true)
            || self.config.terminal_restore_session == Some(false)
        {
            return None;
        }
        self.collect_terminal_session(slots, true)
            .or_else(|| self.opening.standalone_terminal.clone())
    }

    fn collect_terminal_session(
        &self,
        slots: &[(DocumentId, usize)],
        tmux_only: bool,
    ) -> Option<TerminalSession> {
        let t = &self.terminal;
        let mut columns: Vec<Vec<SavedShell>> = vec![Vec::new(); t.group_count()];
        let mut active = None;
        let focused = t.tab().map(|tab| tab.id);
        for (at, column) in columns.iter_mut().enumerate() {
            for root in t.group_tabs(at) {
                let mut split = root.saved_split(tmux_only);
                for tab in root
                    .split_order()
                    .into_iter()
                    .filter(|tab| tab.restore_shell(tmux_only))
                {
                    if Some(tab.id) == focused {
                        active = Some((at, column.len()));
                    }
                    column.push(SavedShell {
                        cwd: bytes_path(&tab.cwd),
                        name: tab.name.clone(),
                        shell: tab.shell.clone(),
                        output: tab.output.clone().unwrap_or_default(),
                        tmux_session: tab.tmux_session.clone(),
                        split: split.take(),
                    });
                }
            }
        }
        for (i, cwd) in t.want.iter().enumerate() {
            let tmux_session = t.want_tmux_sessions.get(i).cloned().flatten();
            if tmux_only && tmux_session.is_none() {
                continue;
            }
            let at = t.want_groups.get(i).copied().unwrap_or(t.group_at);
            if let Some(column) = columns.get_mut(at) {
                column.push(SavedShell {
                    cwd: bytes_path(cwd),
                    name: t.want_names.get(i).cloned().unwrap_or_default(),
                    shell: t.want_shells.get(i).cloned().flatten(),
                    output: t.want_outputs.get(i).cloned().unwrap_or_default(),
                    tmux_session,
                    split: t.want_splits.get(i).cloned().flatten(),
                });
            }
        }
        // 只有运行配置的那一栏不记。
        let mut placements = Vec::new();
        for (pane, id) in self.editor.panes.tree.panes().into_iter().enumerate() {
            let (tabs, current) = self.editor.pane_tabs(id);
            let mut tab = 0;
            for doc in tabs {
                let terminal = columns
                    .iter()
                    .enumerate()
                    .any(|(at, column)| !column.is_empty() && t.editor_at(at) == Some(doc));
                if terminal {
                    placements.push((
                        doc,
                        TerminalEditor {
                            pane,
                            tab,
                            active: current == Some(doc),
                        },
                    ));
                }
                if terminal || slots.iter().any(|(id, _)| *id == doc) {
                    tab += 1;
                }
            }
        }
        let active = active.map_or(0, |(at, index)| {
            columns[..at].iter().map(Vec::len).sum::<usize>() + index
        });
        let groups: Vec<TerminalGroup> = columns
            .iter()
            .enumerate()
            .filter(|(_, column)| !column.is_empty())
            .map(|(at, column)| TerminalGroup {
                tabs: column.len(),
                share: t.groups.get(at).map_or(1.0, |group| group.share),
                other_dock: t.editor_at(at).is_none() && t.group_dock(at) == Dock::Other,
                editor: t.editor_at(at).and_then(|id| {
                    placements
                        .iter()
                        .find(|(doc, _)| *doc == id)
                        .map(|(_, place)| *place)
                }),
            })
            .collect();
        let mut all: Vec<_> = columns.into_iter().flatten().collect();
        let mut splits = Vec::new();
        for (at, shell) in all.iter_mut().enumerate() {
            if let Some(layout) = shell.split.take() {
                splits.resize(at, None);
                splits.push(Some(layout));
            }
        }
        let saving = self.terminal_outputs_dir().is_some();
        (!all.is_empty()).then(|| TerminalSession {
            active: t.want_active.unwrap_or(active),
            splits,
            tabs: all.iter().map(|s| s.cwd.clone()).collect(),
            names: all.iter().map(|s| s.name.clone()).collect(),
            shells: (all.iter())
                .map(|s| s.shell.clone().unwrap_or_default())
                .collect(),
            tmux_sessions: all
                .iter()
                .map(|s| s.tmux_session.clone().unwrap_or_default())
                .collect(),
            outputs: (all.iter())
                .filter(|_| saving)
                .map(|s| s.output.clone())
                .collect(),
            open: t.primary.open,
            other_open: t.other.open && groups.iter().any(|g| g.other_dock),
            maximized: t.primary.maximized,
            other_maximized: t.other.maximized && groups.iter().any(|g| g.other_dock),
            right: groups
                .iter()
                .any(|g| g.other_dock)
                .then(|| self.terminal_right()),
            groups: if groups.len() > 1 || groups.iter().any(|g| g.editor.is_some() || g.other_dock)
            {
                groups
            } else {
                Vec::new()
            },
        })
    }

    pub(in crate::app) fn can_restore_terminal(&self) -> bool {
        self.terminal_enabled()
            && self.config.terminal_restore_session != Some(false)
            && self.terminal.tab_count() == 0
            && self.terminal.want.is_empty()
    }

    /// 打开目录时按现场重开上次的终端标签，各在原来的目录里，先写回上次的输出（程序不恢复）。
    ///
    /// 已有 shell 时不动；面板保存时等打开面板再建，编辑器中的 shell 立即恢复。
    pub(in crate::app) fn restore_terminal(&mut self, session: &TerminalSession) {
        if !self.can_restore_terminal() {
            return;
        }
        let root = self.editor.root().map(PathBuf::from);
        let mut markers: Vec<_> = self.terminal.groups.iter().map(|g| g.editor).collect();
        let missing = session.groups.iter().enumerate().any(|(at, group)| {
            group.editor.is_some()
                && markers
                    .get(at)
                    .copied()
                    .flatten()
                    .and_then(|id| self.editor.document(id))
                    .is_none()
        });
        if missing {
            // 通常备份恢复已放好标签；直接恢复终端时也用同一套插槽合并，避免重复创建。
            let captured: Vec<_> = self
                .editor
                .documents
                .iter()
                .filter_map(|doc| self.session_tab(doc).map(|tab| (doc.id, tab)))
                .collect();
            let mut saved = self.current_session().cloned().unwrap_or_else(|| {
                let slots: Vec<_> = captured
                    .iter()
                    .enumerate()
                    .map(|(at, (id, _))| (*id, at))
                    .collect();
                Session {
                    tabs: captured.iter().map(|(_, tab)| tab.clone()).collect(),
                    active: self.editor.active().and_then(|doc| {
                        slots
                            .iter()
                            .find(|(id, _)| *id == doc.id)
                            .map(|(_, at)| *at)
                    }),
                    panes: self.session_panes(&slots),
                    ..Session::default()
                }
            });
            saved.terminal = Some(session.clone());
            let opened: Vec<_> = saved
                .tabs
                .iter()
                .map(|tab| {
                    captured
                        .iter()
                        .find(|(_, found)| found == tab)
                        .map(|(id, _)| *id)
                })
                .collect();
            markers = crate::app::lifecycle::backup::restore_session_panes(
                &mut self.editor,
                &saved,
                &opened,
                &markers,
            );
        }
        let t = &mut self.terminal;
        // 目录按打开的目录所在的主机换算：现场中远端终端的目录可以只有那台主机上的路径，
        // 不换算会在本机启动 shell。
        let dirs: Vec<PathBuf> = (session.tabs.iter())
            .map(|dir| match &root {
                // Windows 上带盘符的目录属于本机的终端。
                Some(root) if !cfg!(windows) || !dir.is_absolute() => {
                    helper::terminal_path(root, dir.clone())
                }
                _ => dir.clone(),
            })
            .collect();
        t.want = dirs.iter().map(|p| os_bytes(p.as_os_str())).collect();
        t.want_names.clone_from(&session.names);
        t.want_outputs.clone_from(&session.outputs);
        t.want_tmux_sessions = session
            .tmux_sessions
            .iter()
            .map(|name| (!name.is_empty()).then(|| name.clone()))
            .collect();
        // 远端目录的 shell 是那台主机上的路径，无法在本机检查；建标签时按那台主机上检测到的
        // shell 确认。
        let saved = session.shells.iter().zip(&dirs);
        t.want_shells = saved
            .map(|(command, dir)| {
                let usable =
                    |c: &String| winc_backend::locate(dir).is_some() || shells::still_usable(c);
                Some(command.clone()).filter(|c| !c.is_empty() && usable(c))
            })
            .collect();
        t.want_active = Some(session.active);
        t.want_splits.clone_from(&session.splits);
        // 分栏：先放好各栏，标签建出来时放进各自那一栏。
        t.groups.clear();
        t.group_at = 0;
        t.panel_at = 0;
        t.want_groups.clear();
        if session.groups.len() > 1
            || session
                .groups
                .iter()
                .any(|g| g.editor.is_some() || g.other_dock)
        {
            for (at, group) in session.groups.iter().enumerate() {
                // 正在用的一栏的标签在 `tabs` 里，这里仍记该栏原来的份额和编辑器标签。
                let mut restored = groups::TermGroup::empty(group.share);
                restored.editor = markers.get(at).copied().flatten();
                if restored.editor.is_none() && group.other_dock {
                    restored.dock = Dock::Other;
                }
                t.groups.push(restored);
                t.want_groups.extend(std::iter::repeat_n(at, group.tabs));
            }
            let panel = t.panel_groups().next().unwrap_or(0);
            t.panel_at = panel;
        }
        let other = session
            .groups
            .iter()
            .any(|group| group.other_dock && group.editor.is_none());
        t.primary.maximized = session.maximized;
        t.primary.grow = None;
        t.other = DockState {
            maximized: other && session.other_maximized,
            ..DockState::default()
        };
        if session.open && session.maximized && session.other_open {
            t.other.maximized = false;
        }
        let editor_sessions = t.groups.iter().any(|group| group.editor.is_some());
        let (mut open, mut other_open) = (session.open, other && session.other_open);
        // 保存之后默认位置换了边：对调两侧，各栏回到原来的一侧。
        if session
            .right
            .is_some_and(|right| right != self.terminal_right())
        {
            self.terminal.swap_docks();
            (open, other_open) = (other_open, open);
        }
        self.sync_terminal_editor_visibility();
        self.set_terminal_open(open);
        self.set_dock_open(Dock::Other, other_open);
        if open || other_open || editor_sessions {
            self.start_terminal();
        }
    }

    /// 窗口建好时按现场恢复终端：启动时恢复的目录在窗口创建之前打开，当时还不能启动辅助进程。
    ///
    /// 后台还在读取目录的标签时不在这里恢复：终端随标签一起恢复（见 `App::poll_prepared_tabs`），
    /// 否则编辑区里的终端标签会建两次。面板直接到位，没有打开动画；测量启动时间时不恢复。
    pub(in crate::app) fn restore_terminal_for_window(&mut self) {
        let standalone = self.opening.standalone_terminal.take();
        if self.frame.bench.silent() || self.restoring_tabs() {
            return;
        }
        let session = self.current_session();
        let terminal = if self.session_path().is_none() {
            standalone.filter(|_| self.config.terminal_tmux == Some(true))
        } else {
            session.and_then(|session| session.terminal.clone())
        };
        if let Some(terminal) = terminal {
            let aux = session.and_then(|session| session.aux.clone());
            self.restore_terminal(&terminal);
            if aux.is_some() {
                self.restore_aux_session(aux.as_ref());
            }
            self.terminal.primary.motion = None;
            self.terminal.other.motion = None;
        }
    }
}

#[cfg(test)]
mod tests;
