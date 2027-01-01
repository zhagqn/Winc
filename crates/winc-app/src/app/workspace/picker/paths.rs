use super::*;
use crate::winc::WindowProxy;
use std::sync::OnceLock;

/// 输入框中的文字 `query` 写的是存在的文件时返回其路径：绝对路径，或以 `~` 开头的路径。
pub(crate) fn typed_path(query: &str, home: Option<&Path>) -> Option<PathBuf> {
    let query = query.trim();
    let path = match query.strip_prefix('~') {
        Some(rest) => home?.join(rest.trim_start_matches(['/', '\\'])),
        None => PathBuf::from(query),
    };
    (path.is_absolute() && winc_backend::fs::is_file(&path)).then_some(path)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ProbeIntent {
    OnEnter,
    Preview,
    Accept,
    KeepSelection,
}

pub(super) struct PathProbe {
    path: PathBuf,
    pub(super) found: Arc<OnceLock<bool>>,
    pub(super) intent: ProbeIntent,
}

impl PathProbe {
    fn start(&self, proxy: Option<WindowProxy>) {
        let Some(proxy) = proxy else {
            let found =
                winc_backend::remote::allow_blocking(|| winc_backend::fs::is_file(&self.path));
            let _ = self.found.set(found);
            return;
        };
        let result = Arc::downgrade(&self.found);
        let file = self.path.clone();
        let debounce = self.intent == ProbeIntent::Preview;
        winc_editor::background::spawn_blocking(move || {
            if debounce {
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
            if let Some(result) = result.upgrade() {
                let _ = result.set(winc_backend::fs::is_file(file));
                let _ = proxy.send_event(UserEvent::Indexed);
            }
        });
    }
}

/// 绝对路径和主目录路径可直接打开，含通配符时仍需查表。
pub(in crate::app::workspace) fn needs_remote_index(input: &str) -> bool {
    let absolute = input.starts_with('/') || remote_path::home_relative(input);
    !input.is_empty() && !input.starts_with(':') && (!absolute || input.contains('*'))
}

/// 用户的主目录；相应的环境变量未设置时为 `None`。
pub(crate) fn home_dir() -> Option<PathBuf> {
    let name = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(name).map(PathBuf::from)
}

impl App {
    /// 粘贴的绝对路径换成文件表中的相对路径。通配符模式保留 `./`，限定从工作区根目录匹配。
    pub(super) fn file_query(&self, query: &str, glob: bool) -> String {
        let index = &self.overlays.picker.index;
        let relative = (self.editor.root()).and_then(|root| match winc_backend::is_remote(root) {
            true if query.starts_with('/') => index.relative(&winc_backend::resolve(root, query)?),
            true => None,
            false => index.relative(Path::new(query)),
        });
        if glob {
            return relative.map_or_else(|| query.to_owned(), |path| format!("./{path}"));
        }
        let query = relative.as_deref().unwrap_or(query);
        let dotted = (query.strip_prefix("./")).or_else(|| query.strip_prefix(".\\"));
        dotted.unwrap_or(query).to_owned()
    }

    pub(super) fn picker_exact_path(
        &mut self,
        query: &str,
        typed: Option<PathBuf>,
        previous: Option<PathProbe>,
    ) -> Option<PathBuf> {
        let picker = &mut self.overlays.picker;
        if picker.recent_files() || query.is_empty() || query.ends_with('/') || query.contains('*')
        {
            return None;
        }
        let root = self.editor.root()?;
        let path = typed.unwrap_or_else(|| picker.index.resolve(root, query));
        if picker.index.indexed(&path) == Some(true) {
            return Some(path);
        }
        if !winc_backend::is_remote(&path) {
            return winc_backend::fs::is_file(&path).then_some(path);
        }
        if let Some(probe) = previous.filter(|probe| probe.path == path) {
            if let Some(found) = probe.found.get() {
                return found.then_some(path);
            }
            picker.probe = Some(probe);
            return None;
        }
        let probe = PathProbe {
            path,
            found: Arc::default(),
            intent: if query.contains('/') || query.starts_with('.') {
                ProbeIntent::Preview
            } else {
                ProbeIntent::OnEnter
            },
        };
        if probe.intent == ProbeIntent::Preview {
            probe.start(self.link.proxy.clone());
        }
        picker.probe = Some(probe);
        None
    }

    pub(in crate::app) fn picker_enter(&mut self) {
        if let Some(probe) = &mut self.overlays.picker.probe
            && probe.intent != ProbeIntent::KeepSelection
            && self.overlays.picker.selected == 0
        {
            let start = probe.intent == ProbeIntent::OnEnter;
            probe.intent = ProbeIntent::Accept;
            if start {
                probe.start(self.link.proxy.clone());
            }
            return;
        }
        self.picker_accept();
    }
}
