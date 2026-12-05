# AnythingJumper

Jump to all adaptations for other editors.

Open the file you are editing in OpenIDEA in an external editor, at the same
cursor position, or open the whole project there: VS Code, Trae, Cursor,
Windsurf, Void, Kiro, Qoder, CatPaw, Antigravity, CodeBuddy, CodeArts IDE,
ZCode and iFlyCode.

AnythingJumper is an [OpenIDEA](https://github.com/l0ng-ai/openidea) plugin. It
is a Rust WebAssembly component built on the OpenIDEA plugin SDK.

> 中文版：[README.md](README.md)

## What it does

- **With a file open** — opens the same project and file in the target editor
  and puts the caret on the same line and column (VS Code-style `-g
  file:line:column`).
- **With a folder selected** in the Project tool window — opens that folder.
- **With no editor focused** — opens the project root.
- **Workspace file** — if `Workspace file` is set in the settings, the
  `.code-workspace` file is opened instead of the folder, so multi-root
  projects keep their layout.
- **Cursor position** — line and column are 1-based, read from the focused
  editor's first caret.

If the target editor cannot be started, AnythingJumper shows an actionable
error. On Windows, a missing CLI or invalid executable path points to the
corresponding path setting instead of displaying garbled console output.

## Usage

| Where | What |
| --- | --- |
| Editor, editor tab and Project view context menus | **AnythingJumper** submenu → *Open in Default Editor* / *Open File (Ultra-Fast)* / *Switch Default Editor…* |
| Tools menu | *Open in Default Editor* / *Open File (Ultra-Fast)* / *Switch Default Editor…* / *Settings…* |
| `Alt+Shift+O` | Open in the default editor and jump to the cursor line |
| `Alt+Shift+P` | Ultra-fast jump — on macOS opens the file without loading the project; on Windows/Linux identical to `Alt+Shift+O` |
| Status bar | Click **Open in &lt;editor&gt;**, then choose to jump, open a specific editor, switch the persistent default, or configure executable paths in *AnythingJumper Settings…* |
| Find Action | `AnythingJumper: Open in Default Editor`, `AnythingJumper: Open File (Ultra-Fast)`, `AnythingJumper: Switch Default Editor…`, `AnythingJumper: Settings…` |

Use **AnythingJumper: Switch Default Editor…** to pick an editor and remember it
across restarts. The current default is shown in the status bar and marked in
the picker. The status-bar per-editor entries do not change it.

The editor used by the shortcut and default jump can also be set with **Default
editor** in Settings › AnythingJumper. Changing that setting replaces the quick
choice made with the switcher.

## Settings

- **Default editor** — the target of `Alt+Shift+O` and default jumps when no
  quick choice is stored. Changing it replaces the stored quick choice.
- **Launcher** — `auto` (default), `windows`, `macos` or `linux`. Auto detects
  Windows from the project path and uses macOS otherwise. Choose `linux` to
  launch through `sh`.
- **Workspace file** — optional `.code-workspace` path, relative to the project
  root or absolute.
- **One executable path per editor** — full path to the editor binary (Windows)
  or `.app` bundle (macOS). Leave it empty to use the CLI name from `PATH`
  (`code`, `cursor`, `trae`, …) on Windows/Linux, or the application name with
  `open -a` on macOS. If `trae` is not on `PATH`, set **Trae executable** to the
  full `Trae.exe` path; use **Trae CN executable** for Trae CN.

Choose **AnythingJumper: Settings…** from Tools, Find Action or the status bar
to open these settings directly. Paths with spaces are passed as single
arguments and do not need quoting.

## Permissions

AnythingJumper asks for the lowest capabilities it can work with:

| Capability | Why |
| --- | --- |
| `editor.read` (required) | Read the focused file path and the caret position. |
| `project.read` (required) | Read the project root and tell a selected file from a folder. |
| `storage` (required) | Remember the editor chosen with **Switch Default Editor…** across restarts. |
| `process:cmd` (optional, Windows) | Run `cmd /C start "" …` to launch the configured editor without blocking the IDE. |
| `process:open` (optional, macOS) | Run `open -a …` to launch the configured editor or `.app` bundle. |
| `process:sh` (optional, Linux) | Run `sh -c …` to launch the configured editor. |

The launchers are **optional** because they are high-risk: grant only the one
your platform needs in **Settings › Plugins › AnythingJumper**. Windows users
grant **Run cmd**, macOS users grant **Run open**, Linux users grant **Run sh**.
Until then a jump fails with a message naming the capability to enable.

AnythingJumper never reads the contents of the external editor, never writes to
the project, and does not use the network.

## Build

Requirements: Rust (stable) and the `wasm32-wasip2` target.

```powershell
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
New-Item -ItemType Directory -Force dist
Copy-Item target\wasm32-wasip2\release\anythingjumper_openidea.wasm dist\plugin.wasm
```

The OpenIDEA SDK sources for release `v0.1.57` are vendored under
`vendor/openidea-plugin`, so Cargo does not need to clone the SDK with Git.
Other Rust dependencies are downloaded from crates.io on the first build.

With the `openidea-plugin` tool installed, `openidea-plugin build` does the
build, copies the component to `dist/plugin.wasm` and validates the package;
`openidea-plugin link` loads this folder in the IDE while developing
(Settings › Plugins › *Reload from disk* after a rebuild).

> Machine-specific build notes (workaround when MSVC `link.exe` is missing) are
> in [.trae/RULES.md](.trae/RULES.md).

## Install

- **From disk** — Settings › Plugins › gear menu › *Install Plugin from Disk…*
  and choose this folder.
- **From a package** — zip the folder (`plugin.toml`, `dist/plugin.wasm`,
  `settings.schema.json`, `icon.svg`) and use *Install Plugin from Package
  File…*.
- **While developing** — add the folder to `links.json` in OpenIDEA's plugins
  directory, or run `openidea-plugin link`.

After installing, open the plugin's details and allow the required
capabilities plus the launcher for your platform.

## Publish

The plugin id is `amazingyht.anythingjumper`. To list it in the community
marketplace, sign the package and open a pull request in
[openidea-plugins](https://github.com/AmazingYHT/openidea-plugins) as described
in that repository's README:

1. `openidea-plugin pack . --key <publisher>.key --publisher <publisher>`
2. Attach the `.oiplugin` file to a GitHub release and note its SHA-256.
3. Add `publishers/<publisher>.toml` (first time) and
   `plugins/amazingyht.anythingjumper.toml`.

## License

Apache-2.0. See [LICENSE](LICENSE).
