# AnythingJumper

一键跳转到其他编辑器。

在 OpenIDEA 里把你正在编辑的文件（连同光标位置）或整个项目，用外部编辑器打开：VS Code、Trae、Cursor、Windsurf、Void、Kiro、Qoder、CatPaw、Antigravity、CodeBuddy、华为码道 CodeArts IDE、ZCode、讯飞 iFlyCode。

AnythingJumper 是一个 [OpenIDEA](https://github.com/l0ng-ai/openidea) 插件，用 Rust 编写、编译为 WebAssembly 组件，基于 OpenIDEA 插件 SDK 构建。

> English version: [README.en.md](README.en.md)

## 功能

- **打开文件时** —— 在目标编辑器里打开同一个项目和文件，并把光标定位到相同的行列（VS Code 风格的 `-g file:line:column`）。
- **在项目视图选中文件夹时** —— 打开该文件夹。
- **没有聚焦的编辑器时** —— 打开项目根目录。
- **工作区文件** —— 如果在设置里配置了 `Workspace file`，则打开 `.code-workspace` 文件而不是文件夹，多根项目能保持原有布局。
- **光标位置** —— 行列均从 1 开始计数，读取自当前聚焦编辑器的第一个光标。

如果目标编辑器无法启动，AnythingJumper 会给出可操作的错误提示。在 Windows 上，CLI 缺失或可执行路径无效时，会指向对应的路径设置，而不是显示乱码的控制台输出。

## 使用方式

| 位置 | 说明 |
| --- | --- |
| 编辑器、编辑器标签、项目视图的右键菜单 | **AnythingJumper** 子菜单 → *Open in Default Editor* / *Open File (Ultra-Fast)* / *Switch Default Editor…* |
| Tools 菜单 | *Open in Default Editor* / *Open File (Ultra-Fast)* / *Switch Default Editor…* / *Settings…* |
| `Alt+Shift+O` | 用默认编辑器打开，并跳到光标所在行 |
| `Alt+Shift+P` | 极速跳转：macOS 上只打开文件、不加载项目；Windows/Linux 上与 `Alt+Shift+O` 完全相同 |
| 状态栏 | 点击 **Open in &lt;editor&gt;**，可选择跳转、用指定编辑器打开、切换持久化默认编辑器，或在 *AnythingJumper Settings…* 里配置可执行路径 |
| Find Action | `AnythingJumper: Open in Default Editor`、`AnythingJumper: Open File (Ultra-Fast)`、`AnythingJumper: Switch Default Editor…`、`AnythingJumper: Settings…` |

使用 **AnythingJumper: Switch Default Editor…** 选择一个编辑器，并在重启后记住它。当前默认编辑器会显示在状态栏，并在选择器里标记出来。状态栏里每个编辑器的快捷入口不会改变这个默认值。

快捷键和默认跳转使用的编辑器，也可以在 Settings › AnythingJumper 的 **Default editor** 里设置。修改该设置会替换掉用切换器做出的快捷选择。

## 设置

- **Default editor** —— `Alt+Shift+O` 和默认跳转的目标（当没有存储快捷选择时）。修改它会替换已存储的快捷选择。
- **Launcher** —— `auto`（默认）、`windows`、`macos` 或 `linux`。auto 会根据项目路径判断 Windows，否则使用 macOS。选 `linux` 则通过 `sh` 启动。
- **Workspace file** —— 可选的 `.code-workspace` 路径，相对于项目根目录或绝对路径。
- **每个编辑器一个可执行路径** —— 编辑器二进制文件（Windows）或 `.app` 包（macOS）的完整路径。留空则使用 `PATH` 里的 CLI 名称（`code`、`cursor`、`trae` 等，Windows/Linux），或 macOS 上配合 `open -a` 使用的应用名称。如果 `trae` 不在 `PATH` 里，把 **Trae executable** 设为 `Trae.exe` 的完整路径；Trae CN 用 **Trae CN executable**。

从 Tools、Find Action 或状态栏选择 **AnythingJumper: Settings…** 可直接打开这些设置。带空格的路径会作为单个参数传递，无需加引号。

## 权限

AnythingJumper 只申请能正常工作所需的最低能力：

| 能力 | 用途 |
| --- | --- |
| `editor.read`（必需） | 读取当前聚焦的文件路径和光标位置。 |
| `project.read`（必需） | 读取项目根目录，并区分选中的是文件还是文件夹。 |
| `storage`（必需） | 记住用 **Switch Default Editor…** 选择的编辑器，重启后不丢失。 |
| `process:cmd`（可选，Windows） | 运行 `cmd /C start "" …` 启动配置的编辑器，不阻塞 IDE。 |
| `process:open`（可选，macOS） | 运行 `open -a …` 启动配置的编辑器或 `.app` 包。 |
| `process:sh`（可选，Linux） | 运行 `sh -c …` 启动配置的编辑器。 |

启动器能力是**可选**的，因为它们风险较高：只在 **Settings › Plugins › AnythingJumper** 里授予你当前平台需要的那一个。Windows 用户授予 **Run cmd**，macOS 用户授予 **Run open**，Linux 用户授予 **Run sh**。未授予前跳转失败，错误信息会告诉你需要启用哪个能力。

AnythingJumper 从不读取外部编辑器的内容，从不写入项目，也不使用网络。

## 构建

需要：Rust（stable）和 `wasm32-wasip2` 目标。

```powershell
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
New-Item -ItemType Directory -Force dist
Copy-Item target\wasm32-wasip2\release\anythingjumper_openidea.wasm dist\plugin.wasm
```

`v0.1.57` 版本的 OpenIDEA SDK 源码已放在 `vendor/openidea-plugin` 下，所以 Cargo 不需要用 Git 克隆 SDK。其余 Rust 依赖会在首次构建时从 crates.io 下载。

安装 `openidea-plugin` 工具后，`openidea-plugin build` 会完成构建、把组件复制到 `dist/plugin.wasm` 并校验包；`openidea-plugin link` 可在开发时把该目录加载到 IDE（重建后在 Settings › Plugins 里点 *Reload from disk*）。

> 本机构建注意事项（MSVC link.exe 缺失时的变通方案）见 [.trae/RULES.md](.trae/RULES.md)。

## 安装

- **从磁盘安装** —— Settings › Plugins › 齿轮菜单 › *Install Plugin from Disk…*，选择该文件夹。
- **从安装包安装** —— 把文件夹打包成 zip（`plugin.toml`、`dist/plugin.wasm`、`settings.schema.json`、`icon.svg`），再用 *Install Plugin from Package File…*。
- **开发时** —— 把文件夹加入 OpenIDEA 插件目录的 `links.json`，或运行 `openidea-plugin link`。

安装完成后，打开插件详情，允许必需的能力以及你当前平台的启动器能力。

## 发布

插件 id 为 `amazingyht.anythingjumper`。要在社区市场上架，需签名包并按该仓库 README 所述，向 [openidea-plugins](https://github.com/AmazingYHT/openidea-plugins) 提交 PR：

1. `openidea-plugin pack . --key <publisher>.key --publisher <publisher>`
2. 把 `.oiplugin` 文件附加到 GitHub Release，并记录其 SHA-256。
3. 添加 `publishers/<publisher>.toml`（首次）和 `plugins/amazingyht.anythingjumper.toml`。

## 许可证

Apache-2.0。参见 [LICENSE](LICENSE)。
