//! AnythingJumper for OpenIDEA: open the current file (and cursor position) or
//! the project in an external editor — VS Code, Trae, Cursor, Windsurf, Void,
//! Kiro, Qoder, CatPaw, Antigravity, CodeBuddy, CodeArts IDE, ZCode or iFlyCode.
//!
//! The sandbox cannot start programs by itself: the plugin asks the host to
//! run the platform launcher (`cmd` on Windows, `open` on macOS, `sh` on
//! Linux) with the executable the user configured in
//! Settings › AnythingJumper. Each launcher is an optional `process:` grant.

use openidea_plugin::host::{self};
use openidea_plugin::{
    Context, Error, Invocation, PickItem, Plugin, StatusItem, StatusMenuEntry, TextEditor,
    register_plugin,
};

/// Id of the status bar item declared in `plugin.toml`.
const STATUS_ID: &str = "anythingjumper";
const DEFAULT_EDITOR_KEY: &str = "defaultEditorKey";

struct Editor {
    /// Stable id, also used by the `open-<key>` commands.
    key: &'static str,
    name: &'static str,
    /// Command-line launcher looked up on PATH.
    cli: &'static str,
    /// Application name used with `open -a` on macOS.
    mac_app: &'static str,
    /// Setting holding a custom executable or bundle path.
    path_setting: &'static str,
}

const EDITORS: &[Editor] = &[
    Editor {
        key: "vscode",
        name: "Visual Studio Code",
        cli: "code",
        mac_app: "Visual Studio Code",
        path_setting: "vscodePath",
    },
    Editor {
        key: "trae",
        name: "Trae",
        cli: "trae",
        mac_app: "Trae",
        path_setting: "traePath",
    },
    Editor {
        key: "trae-cn",
        name: "Trae CN",
        cli: "trae-cn",
        mac_app: "Trae CN",
        path_setting: "traeCnPath",
    },
    Editor {
        key: "cursor",
        name: "Cursor",
        cli: "cursor",
        mac_app: "Cursor",
        path_setting: "cursorPath",
    },
    Editor {
        key: "windsurf",
        name: "Windsurf",
        cli: "windsurf",
        mac_app: "Windsurf",
        path_setting: "windsurfPath",
    },
    Editor {
        key: "void",
        name: "Void",
        cli: "void",
        mac_app: "Void",
        path_setting: "voidPath",
    },
    Editor {
        key: "kiro",
        name: "Kiro",
        cli: "kiro",
        mac_app: "Kiro",
        path_setting: "kiroPath",
    },
    Editor {
        key: "qoder",
        name: "Qoder",
        cli: "qoder",
        mac_app: "Qoder",
        path_setting: "qoderPath",
    },
    Editor {
        key: "catpaw",
        name: "CatPaw",
        cli: "catpaw",
        mac_app: "CatPaw",
        path_setting: "catpawPath",
    },
    Editor {
        key: "antigravity",
        name: "Antigravity",
        cli: "antigravity",
        mac_app: "Antigravity",
        path_setting: "antigravityPath",
    },
    Editor {
        key: "codebuddy",
        name: "CodeBuddy",
        cli: "codebuddy",
        mac_app: "CodeBuddy",
        path_setting: "codebuddyPath",
    },
    Editor {
        key: "codearts",
        name: "CodeArts IDE",
        cli: "codearts",
        mac_app: "CodeArts IDE",
        path_setting: "codeartsPath",
    },
    Editor {
        key: "zcode",
        name: "ZCode",
        cli: "zcode",
        mac_app: "ZCode",
        path_setting: "zcodePath",
    },
    Editor {
        key: "iflycode",
        name: "iFlyCode",
        cli: "iflycode",
        mac_app: "iFlyCode",
        path_setting: "iflycodePath",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Platform {
    Windows,
    Macos,
    Linux,
}

#[derive(Default)]
struct AnythingJumper {
    /// Launcher processes (cmd/open/sh) kept alive until they exit. A dropped
    /// child handle kills a still-running launcher, so we hold it and reap it
    /// once it has exited — never while the editor it started is still open.
    launches: Vec<host::Child>,
}

/// One of the plugin's settings as a string; `None` when unset.
fn setting(key: &str) -> Option<String> {
    let raw = host::setting(key)?;
    serde_json::from_str::<serde_json::Value>(&raw)
        .ok()?
        .as_str()
        .map(str::to_owned)
}

fn configured_path(editor: &Editor) -> Option<String> {
    setting(editor.path_setting)
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

fn default_editor() -> &'static Editor {
    host::storage::get(DEFAULT_EDITOR_KEY)
        .ok()
        .flatten()
        .and_then(|key| EDITORS.iter().find(|e| e.key == key))
        .or_else(|| {
            setting("defaultEditor").and_then(|name| EDITORS.iter().find(|e| e.name == name))
        })
        .unwrap_or(&EDITORS[0])
}

fn editor_by_key(key: &str) -> Result<&'static Editor, Error> {
    EDITORS
        .iter()
        .find(|e| e.key == key)
        .ok_or_else(|| Error::NotFound(format!("editor {key}")))
}

fn pick_editor(title: &str) -> Result<&'static Editor, Error> {
    let current = default_editor();
    let items: Vec<PickItem> = EDITORS
        .iter()
        .map(|e| {
            let description = if e.key == current.key {
                format!("{} (current default)", e.cli)
            } else {
                e.cli.to_owned()
            };
            PickItem::new(e.key, e.name).description(&description)
        })
        .collect();
    match host::pick(title, &items)? {
        Some(key) => editor_by_key(&key),
        None => Err(Error::Cancelled),
    }
}

fn is_absolute(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with('/')
        || path.starts_with('\\')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

fn join_path(root: &str, relative: &str) -> String {
    if root.is_empty() {
        return relative.to_owned();
    }
    let separator = if root.contains('\\') || (root.as_bytes().get(1) == Some(&b':')) {
        '\\'
    } else {
        '/'
    };
    let mut path = root.trim_end_matches(|c| c == '/' || c == '\\').to_owned();
    path.push(separator);
    path.push_str(relative.trim_start_matches(|c| c == '/' || c == '\\'));
    path
}

/// A single shell word, quoted for `sh -c`.
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

fn platform(root: &str, target: &str) -> Platform {
    match setting("platform").as_deref() {
        Some("windows") => Platform::Windows,
        Some("macos") => Platform::Macos,
        Some("linux") => Platform::Linux,
        _ => {
            let probe = if root.is_empty() { target } else { root };
            let bytes = probe.as_bytes();
            if probe.starts_with('\\') || (bytes.len() >= 2 && bytes[1] == b':') {
                Platform::Windows
            } else {
                Platform::Macos
            }
        }
    }
}

/// Where to open and at which position.
struct Target {
    /// The file to open; `None` opens a folder or workspace only.
    file: Option<String>,
    /// A folder or workspace file to open as well.
    container: Option<String>,
    /// 1-based line and column of the cursor.
    position: Option<(u32, u32)>,
    root: String,
}

fn cursor_of(editor: &TextEditor) -> Option<(u32, u32)> {
    let selections = editor.selections().ok()?;
    let range = selections.first()?;
    Some((range.start.line + 1, range.start.character + 1))
}

impl AnythingJumper {
    fn jump(
        &mut self,
        ctx: &Invocation,
        chosen: Option<&'static Editor>,
        fast: bool,
    ) -> Result<Option<String>, Error> {
        let editor = chosen.unwrap_or_else(default_editor);
        let focused = ctx.editor();
        let mut target_path = ctx
            .selected_paths()
            .into_iter()
            .next()
            .or_else(|| focused.as_ref().map(|e| e.path()))
            .unwrap_or_default();

        let mut project = ctx.project();
        if target_path.is_empty() {
            if let Some(p) = &project {
                target_path = p.root()?;
            }
        }
        if target_path.is_empty() {
            return Err(Error::Failed("Open a project or a file first.".into()));
        }
        if project.is_none() {
            project = host::project_of(&target_path);
        }
        let root = project
            .as_ref()
            .and_then(|p| p.root().ok())
            .unwrap_or_default();

        // Detect whether the target is a file and where the cursor is. Both
        // jump variants land on the cursor line (matching EditorJumper).
        let cursor = focused
            .as_ref()
            .filter(|e| e.path() == target_path)
            .and_then(cursor_of);
        let mut is_file = cursor.is_some();
        let mut fallback = None;
        if !is_file {
            if let Some(p) = &project {
                if p.read_file(&target_path).is_ok() {
                    is_file = true;
                    fallback = Some((1, 1));
                }
            }
        }
        let position = cursor.or(fallback);

        let workspace = setting("workspaceFile")
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty())
            .map(|s| {
                if is_absolute(&s) {
                    s
                } else {
                    join_path(&root, &s)
                }
            });

        // EditorJumper semantics: the fast variant (Alt+Shift+P) only differs
        // on macOS, where it opens the file alone without loading the project
        // (faster when the project isn't already open in the editor). On
        // Windows/Linux it behaves exactly like the standard jump.
        let plat = platform(&root, &target_path);
        let file_only = fast && is_file && matches!(plat, Platform::Macos);
        let container = if file_only {
            None
        } else if is_file {
            workspace.or_else(|| (!root.is_empty()).then(|| root.clone()))
        } else if !root.is_empty() && target_path != root {
            Some(target_path.clone())
        } else {
            workspace.or_else(|| Some(target_path.clone()))
        }
        .filter(|s| !s.is_empty());

        let target = Target {
            file: is_file.then(|| target_path.clone()),
            container,
            position,
            root,
        };
        let (program, args) = launch_command(editor, &target);

        let Some(project) = project else {
            return Err(Error::Failed(
                "Open the file from an OpenIDEA project.".into(),
            ));
        };
        // Launch without blocking: `start` returns a detached child right away
        // instead of waiting for the editor to close (which would exceed the
        // host's 5 s command budget and time out). The launcher (cmd/open/sh)
        // exits almost immediately after opening the editor.
        let cmd = host::Command::new(&program).args(&args);
        let child = match host::start(&cmd, Some(&project)) {
            Ok(child) => child,
            Err(Error::Denied(capability)) => {
                return Err(Error::Failed(format!(
                    "AnythingJumper needs permission to launch {}. Enable \"{capability}\" in Settings › Plugins › AnythingJumper.",
                    editor.name
                )));
            }
            Err(error) => return Err(error),
        };
        // Reap launchers that already exited, then keep this one until it exits
        // so the handle is never dropped while the launcher is still running.
        self.launches
            .retain(|c| !matches!(c.wait(0), Ok(chunk) if chunk.status.is_some()));
        self.launches.push(child);
        Ok(Some(format!("Opened in {}", editor.name)))
    }

    fn switch_editor(&self) -> Result<Option<String>, Error> {
        let editor = pick_editor("Switch Default Editor")?;
        host::storage::set(DEFAULT_EDITOR_KEY, editor.key)?;
        self.update_status();
        Ok(Some(format!("Default editor set to {}", editor.name)))
    }

    fn update_status(&self) {
        let editor = default_editor();
        let item = StatusItem {
            text: format!("Open in {}", editor.name),
            tooltip: Some(format!(
                "AnythingJumper: open the current file in {}",
                editor.name
            )),
            command: Some("jump".to_owned()),
        };
        let mut menu: Vec<StatusMenuEntry> = vec![
            StatusMenuEntry::action(format!("Open in {}", editor.name), "jump"),
            StatusMenuEntry::action("Switch Default Editor…", "switch-editor")
                .with_description("Remember the selected editor for future jumps"),
            StatusMenuEntry::action("AnythingJumper Settings…", "open-settings")
                .with_description("Configure editor executable paths"),
            StatusMenuEntry::Separator,
            StatusMenuEntry::Header("Open in".to_owned()),
        ];
        for e in EDITORS {
            menu.push(
                StatusMenuEntry::action(format!("Open in {}", e.name), "jump").with_argument(e.key),
            );
        }
        if host::set_status_item_menu(STATUS_ID, &item, &menu).is_err() {
            // Host older than API 1.14: fall back to a plain clickable item.
            let _ = host::set_status_item(STATUS_ID, &item);
        }
    }
}

/// The launcher program and its arguments for `editor`.
fn launch_command(editor: &Editor, target: &Target) -> (String, Vec<String>) {
    let plat = platform(&target.root, target.file.as_deref().unwrap_or_default());
    let position = target.position.map(|(line, column)| {
        format!(
            "{}:{line}:{column}",
            target.file.as_deref().unwrap_or_default()
        )
    });
    match plat {
        Platform::Windows => {
            let program = configured_path(editor).unwrap_or_else(|| editor.cli.to_owned());
            let mut args = vec!["/C".to_owned(), "start".to_owned(), String::new(), program];
            if let Some(container) = &target.container {
                args.push(container.clone());
            }
            if let Some(position) = position {
                args.push("-g".to_owned());
                args.push(position);
            }
            ("cmd".to_owned(), args)
        }
        Platform::Macos => {
            let app = configured_path(editor).unwrap_or_else(|| editor.mac_app.to_owned());
            let mut args = vec!["-a".to_owned(), app];
            if let Some(container) = &target.container {
                args.push(container.clone());
            }
            if let Some(position) = position {
                args.push("--args".to_owned());
                args.push("-g".to_owned());
                args.push(position);
            }
            ("open".to_owned(), args)
        }
        Platform::Linux => {
            let program = configured_path(editor).unwrap_or_else(|| editor.cli.to_owned());
            let mut command = format!("exec {}", shell_quote(&program));
            if let Some(container) = &target.container {
                command.push(' ');
                command.push_str(&shell_quote(container));
            }
            if let Some(position) = position {
                command.push_str(" -g ");
                command.push_str(&shell_quote(&position));
            }
            ("sh".to_owned(), vec!["-c".to_owned(), command])
        }
    }
}

impl Plugin for AnythingJumper {
    fn activate(&mut self, _ctx: &Context) -> Result<(), Error> {
        self.update_status();
        Ok(())
    }

    fn run_command(
        &mut self,
        id: &str,
        ctx: &Invocation,
        arg: Option<&str>,
    ) -> Result<Option<String>, Error> {
        if id == "jump" {
            let editor = match arg.map(str::trim).filter(|key| !key.is_empty()) {
                Some(key) => Some(editor_by_key(key)?),
                None => None,
            };
            // Standard jump (Alt+Shift+O): open project + file and land on the
            // cursor line.
            return self.jump(ctx, editor, false);
        }
        if id == "jump-file" {
            // Ultra-fast jump (Alt+Shift+P): on macOS opens the file without
            // loading the project; on Windows/Linux identical to the standard
            // jump.
            return self.jump(ctx, None, true);
        }
        if id == "switch-editor" {
            return self.switch_editor();
        }
        if id == "open-settings" {
            if host::open_settings(None).is_err() {
                return Ok(Some(
                    "Open Settings › Plugins › AnythingJumper to configure editor paths.".into(),
                ));
            }
            return Ok(None);
        }
        Err(Error::NotFound(format!("command {id}")))
    }
}

register_plugin!(AnythingJumper);
