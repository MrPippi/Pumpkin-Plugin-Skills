<div align="center">

# Pumpkin Plugin Skills

**面向 [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) 插件的 Agent Skills：每个模板在交到你手上之前，都编译过、加载过、由测试玩家玩过**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-17-blue)](#技能目录)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[English](README.md) · [繁體中文](README.zh-TW.md) · 简体中文 · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português (BR)](README.pt-BR.md) · [Русский](README.ru.md)

<table>
<tr>
<td align="center"><h3>17</h3>个技能，各附一个<br>完整的 Cargo 项目</td>
<td align="center"><h3>227</h3>个在真实服务器上运行的场景<br>30 服务器 · 177 Java 玩家 · 20 Bedrock 玩家</td>
<td align="center"><h3>21/21 对 12/21</h3>服务器能加载的项目，<br>有技能与没有技能</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

然后用大白话告诉你的 AI 编程工具：“加一个 /shop 命令，打开一个拿不走东西的箱子菜单”。

> [!NOTE]
> **非官方项目。** 本项目与 Pumpkin 项目、Mojang、Microsoft 无关，也未获得其认可。Pumpkin 仍处于早期开发阶段，插件 API 在每个版本之间都可能变动，所以技能固定对应一个版本：Pumpkin 0.3.1。场景数量是 v0.12.0 的数据。

## 这些数字代表什么

Pumpkin 是用 Rust 编写的 Minecraft 服务器，插件是 WebAssembly 组件。技能给 AI 编程工具提供三样它自己找不准的东西：服务器接受的构建配置、插件 API 各个调用的实际行为，以及 API 不会报告的错误。

- **测出的差别在于构建配置。** 在我们自己的小规模评测中，没有技能的 agent 在 18 个项目里有 11 个配置成了服务器不会加载的编译目标，之后换一批题目再测是 21 个里有 9 个。有技能时每个项目都加载成功。
- **并不是代码写得更好。** 在双方都被告知编译目标之后，没有技能的 agent 也能写出可用的插件，但轮次与花费大约是两倍。
- **样本小、只测了一个模型、题目是我们自己出的。** 方法、数据、评分器出过的错误与局限见 [`eval/RESULTS.md`](eval/RESULTS.md)。

## 技能目录

共 17 个技能，均已以 `wasm32-wasip3` 编译并在 Pumpkin 0.3.1 上运行。机器可读的索引为 [`skills/skills-registry.yml`](skills/skills-registry.yml)。

| 类别 | 技能 | 功能 |
|------|------|------|
| 项目 | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | 能编译、能加载的最小插件项目；加载失败的现象、原因与解决办法对照表；从 0.2.x API 升级的说明 |
| 界面 | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | 用箱子界面做按钮菜单（商店、分页、确认对话框）：只处理自己的菜单、按钮拿不走、不会重复扣款 |
| 命令 | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | 命令：子命令、别名、带类型和可选的参数、自动补全、各子命令的权限 |
| 事件 | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | 事件处理器：修改、取消或观察事件（聊天、加入、破坏方块），以及处理器实际的执行顺序 |
| 调度 | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | 延迟与重复执行的任务：能取消、不重复启动、不残留 |
| 数据 | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | 重启后仍然保留的数据：插件文件夹中的文件、文件权限的声明与批准、保存在玩家身上的数值 |
| 物品 | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | 创建、发放、识别与收回物品：带标记的自定义物品、计数与移除、背包已满 |
| 世界 | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | 读取、放置与移除方块，让服务器与玩家看到的一致：坐标、更新标志、放置后回读确认 |
| 显示 | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | 重新加入或重启后分数不归零的侧边栏记分板、标题、动作栏，以及能持续保留、后加入的玩家也能看到的 Boss 栏 |
| 玩家 | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | 传送（保存位置时要连同世界一起保存）、生命值与饥饿值、游戏模式、经验与状态效果 |
| 特效 | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | 给一位玩家或附近所有人的音效与粒子、停止音效，以及需要自己构造额外数据的彩色粉尘 |
| 配方 | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | 有序与无序合成配方、用标签作材料、只有特定玩家能用的配方，以及服务器接受却不生效的情况 |
| 生物与 AI | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | 生成并操控生物、重启后仍在的宠物，以及服务器真正会执行哪些 AI goal |
| 多世界 | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | 插件自己的世界（竞技场、副本）：打开与卸载、边界、游戏规则与时间，把玩家送进去再送回原处，在里面离线的玩家也一样 |
| 悬浮文字 | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | 会实时更新的悬浮文字、会转动的悬浮物品，以及能接收点击的隐形方框：只放一次，重启后找回来并补好 |
| 战斗 | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | 取消与改变伤害、双方都同意才能对战的 PvP、找出箭矢背后的玩家、把击杀记给最后动手的人，以及死亡事件做不到的事 |
| 插件互通 | [`pumpkin-plugin-messaging`](skills/pumpkin-plugin-messaging/SKILL.md) | 让一个插件使用另一个插件，例如商店与银行：双方的约定、谁可以问、加载顺序，以及分辨被拒绝与对方崩溃 |

每个技能都是一份 `SKILL.md`，包含“服务器实际怎么做”的对照表、模板节选、检查清单，以及哪些内容验证过、哪些没有的记录。技能可以单独安装，不需要其文件夹以外的任何东西。

## 验证方式

```mermaid
flowchart LR
  S["<b>静态</b><br>文档中的代码<br>是模板的节选"] --> C["<b>编译</b><br>release 构建，<br>警告视为错误"]
  C --> R["<b>服务器</b><br>加载到固定版本的<br>Pumpkin"]
  R --> J["<b>Java 玩家</b><br>测试客户端点菜单、<br>打字、挖方块"]
  R --> B["<b>Bedrock 玩家</b><br>无界面客户端加入、<br>聊天、执行命令"]
```

| 层级 | 脚本 | 检查内容 |
|---|---|---|
| 静态 | `node scripts/check-skills.mjs` | registry 与文件夹一致、frontmatter、版本与 `targets.json` 一致、Rust 代码块是模板的节选、技能没有引用自身文件夹以外的文件 |
| 编译 | `node scripts/compile-templates.mjs` | 每个模板针对 WebAssembly 目标做 release 构建，警告视为错误，依赖版本锁定 |
| 实机 | `node scripts/runtime-check.mjs` | 下载固定版本的服务器（核对 SHA-256），在只监听本机回环地址的测试服务器上加载编译好的插件，并根据日志判定结果 |
| 玩家 | `node scripts/client-check.mjs` | 测试客户端连接测试服务器进行实际操作：点菜单、在聊天栏执行命令、发言、挖方块，并报告自己持有和看到的内容。客户端需要 nightly Rust。已在 Windows x64 与 Linux x64 上运行 |
| Bedrock 玩家 | `node scripts/bedrock-check.mjs` | 无界面的 Bedrock 客户端连接测试服务器，聊天、执行命令，并报告收到的内容（聊天、分数、标题、Boss 栏、已打开窗口中的物品）。不会点击、挖掘或移动。需要 Node.js 24 以及它自己的 npm 包（`--install`） |
| 评测（仅本地） | `node scripts/eval-score.mjs` | 把同一个需求分别在有技能和没有技能的情况下交给 agent，再用同一套检查在真实服务器上评分。见 [`eval/`](eval/README.md) |

实机检查不依赖退出码：插件加载失败时 Pumpkin 服务器照常启动，退出码仍是 0。部分场景是对照组（例如故意放入损坏的 `.wasm`），检查器必须将其判定为失败。

脚本需要 Node.js 22 或更高版本，不需要任何 npm 包；只有 [`verify/bedrock-client/`](verify/bedrock-client) 中的 Bedrock 客户端用到 npm 包。编译需要 rustup 的 stable 工具链和上述编译目标。实机检查可在 Linux x64 与 Windows x64 上运行（即 `targets.json` 固定了服务器二进制文件的平台）。在 Linux 上，此版本的服务器需要 glibc 2.43 或更高版本（Ubuntu 26.04；在 24.04 上无法启动）。前三层在每次变更时都会由 GitHub Actions 运行（[`skills-compile.yml`](.github/workflows/skills-compile.yml)、[`skills-runtime.yml`](.github/workflows/skills-runtime.yml)）。玩家这一层有自己的 workflow（[`skills-client.yml`](.github/workflows/skills-client.yml)），每周运行一次、可手动触发、并在测试客户端变更时运行：有玩家参与的场景偶尔会自行失败，所以它不阻拦每一次变更。Bedrock 这一层同样有自己的 [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml)。

**没有运行过的部分**写在每个技能末尾的表格里，区分“测试客户端运行过”与 `not run`。这里没有任何内容是在真正的游戏客户端上看过的：检查读取的是服务器发送的内容，而不是屏幕上实际显示的样子。

## 安装

使用 [skills CLI](https://github.com/vercel-labs/skills) 直接从本仓库安装。只需要 [Node.js](https://nodejs.org)（用于 `npx`），不需要账号。

1. 在你的插件项目根目录运行：

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. 选择要安装的技能。CLI 会检测你的 AI 工具（Claude Code、Codex、Cursor……），询问要为哪些工具安装，以及使用符号链接（推荐）还是复制。
3. 使用 `npx skills list` 确认结果。

| 目标 | 命令 |
|------|------|
| 列出可用的技能 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| 安装单个技能 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| 为指定工具安装全部技能，不再询问 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| 安装到所有项目（例如 `~/.claude/skills/`） | 在任意 `add` 命令后加上 `-g` |
| 检查是否有更新 | `npx skills check` |
| 更新已安装的技能 | `npx skills update` |
| 移除技能 | `npx skills remove pumpkin-project-setup` |

技能不会自动更新。`npx skills check` 比较的是 `skills-lock.json` 中记录的 Git commit 与本仓库最新的 commit（而不是版本号），所以 `main` 上的任何新 commit 都会显示为有更新。

<details>
<summary>手动安装</summary>

将 `skills/` 下的文件夹复制到你的 AI 工具加载技能的文件夹：

| 工具 | 常见项目路径 |
|------|--------------|
| Claude Code | `.claude/skills/` |
| OpenAI Codex、Gemini CLI | `.agents/skills/` |
| Cursor | `.cursor/skills/` |
| GitHub Copilot | `.github/skills/` |

```bash
git clone https://github.com/MrPippi/Pumpkin-Plugin-Skills.git
mkdir -p .claude/skills
cp -r Pumpkin-Plugin-Skills/skills/pumpkin-* .claude/skills/   # adjust the target for your tool
```

</details>

> [!NOTE]
> 技能路径因工具和版本而异，请查阅你所用工具的文档。许多工具也会把 `.agents/skills/` 作为共享位置读取。

**你用的工具不支持 Agent Skills？** 请在它的指令文件（`AGENTS.md`、`.cursorrules`、`.github/copilot-instructions.md`……）中指向这些技能：

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**完全不用 AI 工具？** 复制 `skills/<技能>/assets/template/` 后直接构建：

```bash
rustup target add wasm32-wasip3
cargo build --release
```

能匹配到技能的请求示例：

```text
“创建一个服务器确实能加载的 Pumpkin 插件项目”
“给新玩家发放一次性的新手礼包，重启后也不会重复发放”
“在侧边栏显示每位玩家的金币，重启后仍然保留”
```

## 兼容性

| 项目 | 支持范围 |
|------|----------|
| Pumpkin 服务器 | Pumpkin 0.3.1（release `0.3.1+26.4.1-26.70`） |
| 插件 API crate | `pumpkin-plugin-api = "=0.3.0"`（MIT OR Apache-2.0） |
| 编译目标 | `wasm32-wasip3` |
| 工具链 | Rust 1.97 或更高版本（stable） |
| Paper、Spigot、Folia、Bukkit | 不支持。这些是 Java 插件平台，请改用同一作者的另一个项目 [MJP Skills](https://github.com/MrPippi/MJP-Skills)（适用于 Paper 插件） |
| Bedrock 客户端 | 加入、聊天、命令与收到的画面数据包由无界面客户端运行过；点菜单、方块与移动未运行，也没有用真正的 Bedrock 客户端试过 |

针对其他 API 版本构建的插件会被服务器拒绝加载，所以技能固定对应一个版本。版本只写在 [`targets.json`](targets.json) 中；模板、文档、CI 都必须与它一致。要从 0.2.x API 升级？请参阅 [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) 的升级说明。

## 更多

<details>
<summary><b>agent 如何使用技能</b></summary>

1. agent 根据技能的描述与触发关键词，将你的请求匹配到某个技能。
2. 它会读取该技能的 `SKILL.md`：何时不该使用、固定的版本、“服务器实际怎么做”及每条事实带来的后果、模板节选、检查清单与验证状态。`examples.md` 涵盖更多场景。
3. 它从 `assets/template/` 中的 Cargo 项目出发，改成你要的功能；该项目已带有服务器所需的构建配置（编译目标、固定版本的 API crate、锁定的依赖）。
4. 技能中标记为 `not run`、`source only` 或 `unverified` 的内容没有在这里测试过，请当作起点而不是保证。

</details>

<details>
<summary><b>仓库结构</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # 技能只有这一份
│   ├── skills-registry.yml       # 全部 17 个技能的索引
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # 至少两个场景
│       └── assets/template/      # 可独立构建的 Cargo 项目
├── verify/
│   ├── runtime/scenarios.json    # 服务器场景，根据服务器日志判定
│   ├── client/                   # 测试客户端与需要玩家操作的场景
│   ├── bedrock-client/           # 无界面的 Bedrock 客户端及其场景
│   └── fixtures/                 # 故意写坏或使用旧版 API 的插件（对照组）
├── eval/                         # 评测：同样的题目，有技能与没有技能的结果对比
├── scripts/                      # 静态检查、模板构建、实机检查、玩家场景检查、评测
├── targets.json                  # 版本的唯一来源
├── CHANGELOG.md
└── CLAUDE.md                     # 供在本仓库工作的 AI agent 使用的维护者规则（繁体中文）
```

</details>

<details>
<summary><b>贡献指南</b></summary>

欢迎贡献。新增技能的步骤：

1. 创建 `skills/<id>/`，在 `assets/template/` 下放一个 Cargo 项目（从现有模板复制，修改 `[package] name`）。它不属于任何 workspace，没有 `path` 依赖；`Cargo.lock` 一并提交。
2. 编写 `SKILL.md` 与 `examples.md`（至少两个场景）。`SKILL.md` 以 300 行以内为目标。每个 `rust` 代码块必须是模板文件的连续节选；错误示例用 `rust,bad` 标记。
3. 在 [`skills/skills-registry.yml`](skills/skills-registry.yml) 中添加该条目。
4. 在 `verify/runtime/scenarios.json` 中至少添加一个场景；行为需要玩家操作时，还要在 `verify/client/scenarios.json` 中添加一个。必须失败的插件放在 `verify/fixtures/<name>/`，不可放进技能。
5. 运行检查：

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. 在每份 README 的技能表中各加一行、更新技能数量，并在 `CHANGELOG.md` 中说明变更。

API 的事实一律来自固定版本 `pumpkin-plugin-api` 的 crate 源代码或实际运行，绝不凭记忆。检查失败要找出原因，而不是放宽检查。完整规则见 [`CLAUDE.md`](CLAUDE.md)。

</details>

[评测](eval/RESULTS.md) · [更新日志](CHANGELOG.md) · [维护规则](CLAUDE.md)

## 许可证

[MIT](LICENSE) © MrPippi。模板只依赖 `pumpkin-plugin-api`（MIT OR Apache-2.0），不含 Pumpkin 服务器（GPL-3.0）的代码。

非 Minecraft 官方产品。未经 Mojang 或 Microsoft 认可，亦与其无关；与 Pumpkin 项目也没有隶属关系。
