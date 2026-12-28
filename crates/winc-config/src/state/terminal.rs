//! 现场里终端的分栏、编辑器标签位置，以及在状态文件中的读写。

use std::collections::BTreeMap;

use crate::json::Json;

/// 标签内的拆分树，叶子按排列顺序对应现场里连续的 shell，不保存运行时编号。
#[derive(Debug, Clone, PartialEq)]
pub enum TerminalLayout {
    /// 单个终端。
    Pane {
        /// 是否为该标签内的前台终端。
        active: bool,
    },
    /// 同一行或一列中的子块。
    Split {
        /// 上下排列为真，左右排列为假，未指定时跟随停靠方向。
        column: Option<bool>,
        /// 各块的相对份额和布局。
        children: Vec<(f32, Self)>,
    },
}

impl TerminalLayout {
    const MAX_DEPTH: usize = 32;

    /// 该布局占用的连续 shell 数。
    pub fn pane_count(&self) -> usize {
        match self {
            Self::Pane { .. } => 1,
            Self::Split { children, .. } => {
                children.iter().map(|(_, child)| child.pane_count()).sum()
            }
        }
    }

    pub(super) fn json(&self, depth: usize) -> Option<Json> {
        if depth > Self::MAX_DEPTH {
            return None;
        }
        match self {
            Self::Pane { active } => Some(Json::Bool(*active)),
            Self::Split { column, children } => {
                let axis = match column {
                    Some(true) => "column",
                    Some(false) => "row",
                    None => "auto",
                };
                let parts = children.iter().map(|(share, child)| {
                    Some(Json::object([
                        ("share", Json::Number(f64::from(*share))),
                        ("layout", child.json(depth + 1)?),
                    ]))
                });
                Some(Json::object([
                    ("axis", Json::String(axis.into())),
                    ("children", Json::Array(parts.collect::<Option<_>>()?)),
                ]))
            }
        }
    }

    fn read(value: &Json, depth: usize) -> Option<Self> {
        if depth > Self::MAX_DEPTH {
            return None;
        }
        if let Some(active) = value.as_bool() {
            return Some(Self::Pane { active });
        }
        let column = match value.get("axis")?.as_str()? {
            "column" => Some(true),
            "row" => Some(false),
            "auto" => None,
            _ => return None,
        };
        let children = value.get("children")?.as_array()?;
        if children.len() < 2 {
            return None;
        }
        let children = children
            .iter()
            .map(|part| {
                let share = part.get("share")?.as_number()? as f32;
                if !share.is_finite() || share <= 0.0 {
                    return None;
                }
                Some((share, Self::read(part.get("layout")?, depth + 1)?))
            })
            .collect::<Option<_>>()?;
        Some(Self::Split { column, children })
    }
}

pub(super) fn read_terminal_splits(
    value: &BTreeMap<String, Json>,
    groups: &[TerminalGroup],
    tabs: usize,
) -> Vec<Option<TerminalLayout>> {
    let Some(splits) = value.get("splits").and_then(Json::as_array) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    let mut groups = groups.iter();
    let mut group = None;
    let mut end = 0;
    let mut at = 0;
    while at < tabs && at < splits.len() {
        if at == end {
            group = groups.next();
            end += group.map_or(tabs, |group| group.tabs);
        }
        if let Some(layout @ TerminalLayout::Split { .. }) = TerminalLayout::read(&splits[at], 0)
            && let count = layout.pane_count()
            && count <= end - at
            && group.is_none_or(|group| group.editor.is_none() || count == group.tabs)
        {
            result.resize(at, None);
            result.push(Some(layout));
            at += count;
        } else {
            at += 1;
        }
    }
    result
}

/// 现场里终端的一栏；编辑器中的一个终端标签也占一栏。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerminalGroup {
    /// 这一栏有几个 shell（拆分的终端分别计数）。
    pub tabs: usize,
    /// 这一栏占面板的份额，各栏按份额的比例分面板。
    pub share: f32,
    /// 这一栏在编辑器中的位置；没有时停靠在终端面板里。
    pub editor: Option<TerminalEditor>,
    /// 该栏是否停靠在保存时默认位置的另一侧（默认位置见 `TerminalSession::right`）。
    pub other_dock: bool,
}

/// 一个终端标签在现场的编辑器窗格和混合标签顺序中的位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalEditor {
    /// 在现场窗格树的叶子顺序中的序号；未拆分时为 0。
    pub pane: usize,
    /// 窗格内的位置，只计算会保存的文件、备份和终端标签。
    pub tab: usize,
    /// 是否为所在窗格的当前标签。
    pub active: bool,
}

/// 读出一栏在编辑区中的位置；窗格或标签的序号不是非负整数时返回 `None`，这一栏停靠在面板里。
fn read_editor(json: &Json) -> Option<TerminalEditor> {
    let editor = json.as_object()?;
    let index = |key| {
        editor
            .get(key)?
            .as_number()
            .filter(|n| n.is_finite() && *n >= 0.0 && n.fract() == 0.0 && *n < usize::MAX as f64)
            .map(|n| n as usize)
    };
    Some(TerminalEditor {
        pane: index("pane")?,
        tab: index("tab")?,
        active: match editor.get("active") {
            Some(active) => active.as_bool()?,
            None => false,
        },
    })
}

/// 读出终端面板 `t` 中的各栏；共有 `tabs` 个标签。
///
/// 只有默认面板的一栏，或各栏的 shell 总数与标签数不符时返回空列表。
pub(super) fn read_terminal_groups(t: &BTreeMap<String, Json>, tabs: usize) -> Vec<TerminalGroup> {
    let groups: Vec<TerminalGroup> = (t.get("groups").and_then(Json::as_array))
        .into_iter()
        .flatten()
        .filter_map(|g| {
            let g = g.as_object()?;
            let count = g.get("tabs")?.as_number().filter(|n| *n >= 1.0)?;
            let share = (g.get("share").and_then(Json::as_number))
                .filter(|n| n.is_finite() && *n > 0.0)
                .unwrap_or(1.0);
            let editor = g.get("editor").and_then(read_editor);
            Some(TerminalGroup {
                tabs: count as usize,
                share: share as f32,
                editor,
                other_dock: editor.is_none()
                    && g.get("otherDock").and_then(Json::as_bool).unwrap_or(false),
            })
        })
        .collect();
    let counted = groups.iter().map(|g| g.tabs).sum::<usize>() == tabs;
    if counted && (groups.len() > 1 || groups.iter().any(|g| g.editor.is_some() || g.other_dock)) {
        groups
    } else {
        Vec::new()
    }
}

/// 写进状态文件的各栏，只有默认面板的一栏时省略。
pub(super) fn terminal_groups_json(groups: &[TerminalGroup]) -> Option<Json> {
    (groups.len() > 1 || groups.iter().any(|g| g.editor.is_some() || g.other_dock)).then(|| {
        let groups = groups.iter().map(|g| {
            let mut fields = vec![
                ("tabs", Json::Number(g.tabs as f64)),
                ("share", Json::Number(f64::from(g.share))),
            ];
            if let Some(editor) = g.editor {
                fields.push((
                    "editor",
                    Json::object(vec![
                        ("pane", Json::Number(editor.pane as f64)),
                        ("tab", Json::Number(editor.tab as f64)),
                        ("active", Json::Bool(editor.active)),
                    ]),
                ));
            } else if g.other_dock {
                fields.push(("otherDock", Json::Bool(true)));
            }
            Json::object(fields)
        });
        Json::Array(groups.collect())
    })
}
