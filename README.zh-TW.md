<div align="center">

# Pumpkin Plugin Skills

**給 [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) 插件用的 Agent Skills：每個範本在交到你手上之前，都編譯過、載入過、由測試玩家玩過**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-17-blue)](#技能目錄)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[English](README.md) · 繁體中文 · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português (BR)](README.pt-BR.md) · [Русский](README.ru.md)

<table>
<tr>
<td align="center"><h3>17</h3>個技能，各附一個<br>完整的 Cargo 專案</td>
<td align="center"><h3>229</h3>個在真實伺服器上跑的情境<br>32 伺服器 · 177 Java 玩家 · 20 Bedrock 玩家</td>
<td align="center"><h3>21/21 對 12/21</h3>伺服器載入得了的專案，<br>有技能與沒有技能</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

接著用白話告訴你的 AI 程式設計工具：「加一個 /shop 指令，打開拿不走東西的箱子選單」。

> [!NOTE]
> **非官方專案。** 本專案與 Pumpkin 專案、Mojang、Microsoft 無關，也未獲其背書。Pumpkin 仍在早期開發，插件 API 每個版本都可能變動，所以技能固定對應一個版本：Pumpkin 0.3.1。情境數量是 v0.12.0 的數字。

## 這些數字代表什麼

Pumpkin 是用 Rust 寫的 Minecraft 伺服器，插件是 WebAssembly 元件。技能給 AI 程式設計工具三樣它自己找不準的東西：伺服器接受的建置設定、插件 API 各個呼叫的實際行為，以及 API 不會回報的錯誤。

- **量到的差別是建置設定。** 在我們自己的小規模評測中，沒有技能的 agent 在 18 個專案裡有 11 個設定成伺服器不會載入的編譯目標，之後換一批題目再測是 21 個有 9 個。有技能時每個專案都載入成功。
- **不是程式碼寫得比較好。** 雙方都被告知編譯目標之後，沒有技能的 agent 也寫得出能用的插件，但回合數與花費大約是兩倍。
- **樣本小、只測一個模型、題目是我們自己出的。** 方法、數字、評分器出過的錯與限制見 [`eval/RESULTS.md`](eval/RESULTS.md)。

## 技能目錄

共 17 個技能，皆已以 `wasm32-wasip3` 編譯並在 Pumpkin 0.3.1 上執行。機器可讀的索引為 [`skills/skills-registry.yml`](skills/skills-registry.yml)。

| 類別 | 技能 | 功能 |
|------|------|------|
| 專案 | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | 能編譯、能載入的最小插件專案；載入失敗的症狀、原因與修法對照表；從 0.2.x API 升級的說明 |
| 介面 | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | 用箱子介面做按鈕選單（商店、分頁、確認對話框）：只處理自己的選單、按鈕拿不走、不會重複扣款 |
| 指令 | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | 指令：子指令、別名、有型別與選填的參數、自動補全、各子指令的權限 |
| 事件 | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | 事件處理器：修改、取消或觀察事件（聊天、加入、破壞方塊），以及處理器實際的執行順序 |
| 排程 | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | 延遲與重複執行的任務：能取消、不重複啟動、不殘留 |
| 資料 | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | 重啟後還在的資料：插件資料夾的檔案、檔案權限的宣告與核准、存在玩家身上的數值 |
| 物品 | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | 建立、發放、辨識與收回物品：有標記的自訂物品、計算與移除、背包已滿 |
| 世界 | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | 讀取、放置與移除方塊，讓伺服器與玩家看到的一致：座標、更新旗標、放置後確認 |
| 顯示 | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | 重新加入或重啟後分數不歸零的側邊欄計分板、標題、動作列，以及留得住、後加入玩家也看得到的 Boss 條 |
| 玩家 | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | 傳送（存位置要連同世界）、生命值與飢餓值、遊戲模式、經驗與效果 |
| 特效 | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | 給一位玩家或附近所有人的音效與粒子、停止音效，以及要自己組額外資料的彩色粉塵 |
| 配方 | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | 有序與無序合成配方、用標籤當材料、只有特定玩家能用的配方，以及伺服器收下卻不理會的情況 |
| 生物與 AI | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | 生成並操控生物、重啟後還在的寵物，以及伺服器真正會執行哪些 AI goal |
| 多世界 | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | 插件自己的世界（競技場、副本）：開啟與卸載、邊界、遊戲規則與時間，把玩家送進去再送回原處，在裡面離線的玩家也一樣 |
| 懸浮文字 | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | 會即時更新的懸浮文字、會轉動的懸浮物品，以及能接收點擊的隱形方框：只放一次，重啟後找回來並補好 |
| 戰鬥 | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | 取消與改變傷害、雙方都同意才能對戰的 PvP、找出箭矢背後的玩家、把擊殺記給最後動手的人，以及死亡事件做不到的事 |
| 插件互通 | [`pumpkin-plugin-messaging`](skills/pumpkin-plugin-messaging/SKILL.md) | 讓一個插件使用另一個插件，例如商店與銀行：雙方的約定、誰可以問、載入順序，以及分辨被拒絕與對方當掉 |

每個技能都是一份 `SKILL.md`，內含「伺服器實際怎麼做」的對照表、範本節錄、檢查清單，以及哪些驗證過、哪些沒有的紀錄。技能可以單獨安裝，不需要資料夾以外的任何東西。

## 驗證方式

```mermaid
flowchart LR
  S["<b>靜態</b><br>文件裡的程式碼<br>是範本的節錄"] --> C["<b>編譯</b><br>release 建置，<br>警告視為錯誤"]
  C --> R["<b>伺服器</b><br>載入固定版本的<br>Pumpkin"]
  R --> J["<b>Java 玩家</b><br>測試客戶端點選單、<br>打字、挖方塊"]
  R --> B["<b>Bedrock 玩家</b><br>無介面客戶端加入、<br>聊天、下指令"]
```

| 層級 | 腳本 | 檢查內容 |
|---|---|---|
| 靜態 | `node scripts/check-skills.mjs` | registry 與資料夾一致、frontmatter、版本與 `targets.json` 一致、Rust 程式碼區塊是範本的節錄、技能沒有引用資料夾外的檔案 |
| 編譯 | `node scripts/compile-templates.mjs` | 每個範本以 WebAssembly 目標做 release 編譯，警告視為錯誤，相依套件版本鎖定 |
| 實機 | `node scripts/runtime-check.mjs` | 下載固定版本的伺服器（核對 SHA-256），在只監聽本機的測試伺服器載入編譯好的插件，並從記錄檔判定結果 |
| 玩家 | `node scripts/client-check.mjs` | 測試客戶端連上測試伺服器實際操作：點選單、在聊天下指令、發言、挖方塊，並回報自己持有與看到的內容。客戶端需要 nightly Rust。已在 Windows x64 與 Linux x64 執行 |
| Bedrock 玩家 | `node scripts/bedrock-check.mjs` | 無介面的 Bedrock 客戶端連上測試伺服器，聊天、下指令，並回報收到的內容（聊天、分數、標題、Boss 條、開啟視窗裡的物品）。不會點擊、挖掘或移動。需要 Node.js 24 與它自己的 npm 套件（`--install`） |
| 評測（僅本機） | `node scripts/eval-score.mjs` | 同一個需求分別在有技能與沒有技能的情況下交給 agent，再用同一套檢查在真的伺服器上評分。見 [`eval/`](eval/README.md) |

實機檢查不看結束碼：插件載入失敗時 Pumpkin 伺服器照常啟動，結束碼仍是 0。部分情境是對照組（例如故意放入壞掉的 `.wasm`），檢查器必須把它判定為失敗。

腳本需要 Node.js 22 以上，不需要任何 npm 套件；只有 [`verify/bedrock-client/`](verify/bedrock-client) 的 Bedrock 客戶端用到。編譯需要 rustup 的 stable 工具鏈與上表的編譯目標。實機檢查可在 Linux x64 與 Windows x64 執行（`targets.json` 有固定伺服器執行檔的平台）。在 Linux 上，這個版本的伺服器需要 glibc 2.43 以上（Ubuntu 26.04；在 24.04 上無法啟動）。前三層在每次變更時都會由 GitHub Actions 執行（[`skills-compile.yml`](.github/workflows/skills-compile.yml)、[`skills-runtime.yml`](.github/workflows/skills-runtime.yml)）。玩家這一層有自己的 workflow（[`skills-client.yml`](.github/workflows/skills-client.yml)），每週一次、手動觸發、以及測試客戶端變更時執行：有玩家參與的情境偶爾會自己失敗，所以不擋每一次變更。Bedrock 這一層同樣有自己的 [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml)。

**沒有跑過的部分**寫在每個技能最後的表格裡，區分「測試客戶端跑過」與 `not run`。這裡沒有任何內容是在真正的遊戲客戶端上看過的：檢查讀的是伺服器送出的內容，不是畫面實際的樣子。

## 安裝

使用 [skills CLI](https://github.com/vercel-labs/skills) 直接從本儲存庫安裝。只需要 [Node.js](https://nodejs.org)（用於 `npx`），不需要帳號。

1. 在你的插件專案根目錄執行：

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. 選擇要安裝的技能。CLI 會偵測你的 AI 工具（Claude Code、Codex、Cursor……），詢問要為哪些工具安裝，以及使用符號連結（建議）還是複製。
3. 使用 `npx skills list` 確認結果。

| 目標 | 指令 |
|------|------|
| 列出可用的技能 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| 安裝單一技能 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| 為指定工具安裝全部技能，不再詢問 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| 安裝到所有專案（例如 `~/.claude/skills/`） | 在任何 `add` 指令後加上 `-g` |
| 檢查是否有更新 | `npx skills check` |
| 更新已安裝的技能 | `npx skills update` |
| 移除技能 | `npx skills remove pumpkin-project-setup` |

技能不會自動更新。`npx skills check` 比對的是 `skills-lock.json` 記錄的 Git commit 與本 repo 最新的 commit（不是版本號），所以 `main` 上任何新 commit 都會顯示為有更新。

<details>
<summary>手動安裝</summary>

將 `skills/` 下的資料夾複製到你的 AI 工具載入技能的資料夾：

| 工具 | 常見專案路徑 |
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
> 技能路徑會因工具與版本而異，請查閱你所用工具的文件。許多工具也會將 `.agents/skills/` 當作共用位置讀取。

**使用的工具不支援 Agent Skills？** 請在它的指令檔（`AGENTS.md`、`.cursorrules`、`.github/copilot-instructions.md`……）中指向這些技能：

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**完全不用 AI 工具？** 複製 `skills/<技能>/assets/template/` 後直接編譯：

```bash
rustup target add wasm32-wasip3
cargo build --release
```

會對應到技能的請求：

```text
「建立一個伺服器真的載入得了的 Pumpkin 插件專案」
「給新玩家一次性的新手禮包，重啟後也不會重複發」
「在側邊欄顯示每位玩家的金幣，重啟後還在」
```

## 相容性

| 項目 | 支援範圍 |
|------|----------|
| Pumpkin 伺服器 | Pumpkin 0.3.1（release `0.3.1+26.4.1-26.70`） |
| 插件 API crate | `pumpkin-plugin-api = "=0.3.0"`（MIT OR Apache-2.0） |
| 編譯目標 | `wasm32-wasip3` |
| 工具鏈 | Rust 1.97 以上（stable） |
| Paper、Spigot、Folia、Bukkit | 不支援。這些是 Java 插件平台，請改用同作者的另一個專案 [MJP Skills](https://github.com/MrPippi/MJP-Skills)（適用於 Paper 插件） |
| Bedrock 客戶端 | 加入、聊天、指令與收到的畫面封包由無介面客戶端跑過；點選單、方塊與移動未執行，也沒有用真正的 Bedrock 客戶端試過 |

用其他 API 版本編譯的插件會被伺服器拒絕載入，所以技能固定對應一個版本。版本只寫在 [`targets.json`](targets.json)；範本、文件、CI 都必須和它一致。從 0.2.x API 升級？請參閱 [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) 的升級說明。

## 更多

<details>
<summary><b>agent 如何使用技能</b></summary>

1. 代理透過技能的描述與觸發關鍵字，將你的請求對應到某個技能。
2. 它會讀取該技能的 `SKILL.md`：何時不該用、固定的版本、「伺服器實際怎麼做」與每項事實的後果、範本節錄、檢查清單與驗證狀態。`examples.md` 涵蓋更多情境。
3. 它從 `assets/template/` 的 Cargo 專案開始改成你要的功能；這個專案已帶有伺服器需要的建置設定（編譯目標、固定版本的 API crate、鎖定的相依套件）。
4. 技能中標示 `not run`、`source only` 或 `unverified` 的內容沒有在這裡測過，請當成起點而不是保證。

</details>

<details>
<summary><b>倉庫結構</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # 技能只有這一份
│   ├── skills-registry.yml       # 全部 17 個技能的索引
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # 至少兩個情境
│       └── assets/template/      # 可獨立編譯的 Cargo 專案
├── verify/
│   ├── runtime/scenarios.json    # 實機情境，從伺服器記錄判定
│   ├── client/                   # 測試客戶端與需要玩家操作的情境
│   ├── bedrock-client/           # 無介面的 Bedrock 客戶端與它的情境
│   └── fixtures/                 # 故意寫壞或用舊版 API 的插件（對照組）
├── eval/                         # 評測：同樣的題目，有技能與沒有技能的結果比較
├── scripts/                      # 靜態檢查、編譯範本、實機檢查、玩家情境檢查、評測
├── targets.json                  # 版本的唯一來源
├── CHANGELOG.md
└── CLAUDE.md                     # 供在此倉庫工作的 AI 代理使用的維護者指引
```

</details>

<details>
<summary><b>貢獻指南</b></summary>

歡迎貢獻。新增技能的步驟：

1. 建立 `skills/<id>/`，在 `assets/template/` 放 Cargo 專案（從既有範本複製，改 `[package] name`）。它不屬於任何 workspace，沒有 `path` 相依；`Cargo.lock` 一併提交。
2. 撰寫 `SKILL.md` 與 `examples.md`（至少兩個情境）。`SKILL.md` 以 300 行內為目標。每個 `rust` 程式碼區塊必須是範本檔案的連續節錄；錯誤示範用 `rust,bad` 標記。
3. 在 [`skills/skills-registry.yml`](skills/skills-registry.yml) 加入該條目。
4. 在 `verify/runtime/scenarios.json` 加至少一個情境；行為需要玩家操作時，也在 `verify/client/scenarios.json` 加一個。必須失敗的插件放 `verify/fixtures/<name>/`，不可放進技能。
5. 執行檢查：

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. 在每份 README 的技能表各加一列、更新技能數量，並在 `CHANGELOG.md` 說明變更。

API 的事實一律來自固定版本 `pumpkin-plugin-api` 的 crate 原始碼或實際執行，不憑記憶。測試失敗要找原因，不可放寬檢查。完整規則記載於 [`CLAUDE.md`](CLAUDE.md)。

</details>

[評測](eval/RESULTS.md) · [更新紀錄](CHANGELOG.md) · [維護規則](CLAUDE.md)

## 授權條款

[MIT](LICENSE) © MrPippi。範本只依賴 `pumpkin-plugin-api`（MIT OR Apache-2.0），不含 Pumpkin 伺服器（GPL-3.0）的程式碼。

非 Minecraft 官方產品。未經 Mojang 或 Microsoft 認可，亦與其無關；與 Pumpkin 專案也無隸屬關係。
