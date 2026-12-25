//! 各窗口只在创建时读取保存的面板尺寸，之后直接使用本窗口的布局。

use crate::app::App;

impl App {
    /// 用状态文件里记下的大小，没有记录的保持原样。
    pub(crate) fn restore_panel_sizes(&mut self) {
        if let Some(width) = self.state.panel_width {
            self.panels.sidebar.width = width.max(winc_theme::MIN_PANEL_WIDTH);
        }
        let sizes = self.state.panel_sizes;
        let restore = |size: &mut f32, saved: f32| {
            if saved > 0.0 {
                *size = saved;
            }
        };
        restore(&mut self.panels.outline.height, sizes.outline);
        restore(&mut self.terminal.height, sizes.terminal_height);
        restore(&mut self.terminal.width, sizes.terminal_width);
        // 双击边缘会恢复默认宽度，0 同样沿用。
        self.terminal.list_width = sizes.terminal_list;
    }
}
