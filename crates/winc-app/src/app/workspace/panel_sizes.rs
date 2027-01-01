//! 创建窗口时读取面板尺寸，切换项目时只恢复该项目的终端布局。

use crate::app::App;
use winc_config::PanelSizes;

impl App {
    /// 用状态文件里记下的大小，没有记录的保持原样。
    pub(crate) fn restore_panel_sizes(&mut self, standalone: bool) {
        if let Some(width) = self.state.panel_width {
            self.panels.sidebar.width = width.max(winc_theme::MIN_PANEL_WIDTH);
        }
        let sizes = self.state.panel_sizes;
        self.overlays.picker.places_size = sizes.places;
        self.preview.markdown.toc_width = self.state.markdown_toc_width;
        self.panels.open_editors.height = (sizes.open_editors > 0.0).then_some(sizes.open_editors);
        if sizes.outline > 0.0 {
            self.panels.outline.height = sizes.outline;
        }
        let session = if standalone {
            self.state.standalone.as_ref()
        } else {
            self.current_session()
        };
        self.restore_terminal_layout(session.map(|s| (s.panel_sizes, s.terminal_right)));
        // 双击边缘会恢复默认宽度，0 同样沿用。
        self.terminal.list_width = sizes.terminal_list;
    }

    pub(super) fn terminal_panel_sizes(&self) -> PanelSizes {
        PanelSizes {
            terminal_height: self.terminal.height,
            terminal_width: self.terminal.width,
            ..PanelSizes::default()
        }
    }

    pub(super) fn restore_terminal_layout(&mut self, layout: Option<(PanelSizes, Option<bool>)>) {
        let (sizes, right) = layout.unwrap_or_default();
        let defaults = self.state.panel_sizes;
        let size = |local: f32, fallback| if local > 0.0 { local } else { fallback };
        self.terminal.height = size(sizes.terminal_height, defaults.terminal_height);
        self.terminal.width = size(sizes.terminal_width, defaults.terminal_width);
        self.window.terminal_right = right;
    }
}
