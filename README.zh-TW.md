# Pumpkin Plugin Skills

[English](README.md) | 繁體中文

給 [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) 插件開發者用的 Agent Skills。Pumpkin 是用 Rust 寫的
Minecraft 伺服器，插件是編譯成 WebAssembly 元件的 Rust crate。

> **非官方專案。** 本專案與 Pumpkin 專案、Mojang、Microsoft 無關，也未獲其背書。Pumpkin 仍在早期開發，
> 插件 API 每個版本都可能變動。

技能採用開放的 `SKILL.md` 格式，支援這個格式的 AI 編碼工具都能用（Claude Code、Codex、Cursor、
GitHub Copilot、Gemini CLI 等）。

## 這套技能的價值

不重寫官方文件，也不教 Rust。價值在於**每個範本發布前都實際編譯過，並放進真的 Pumpkin 伺服器載入過**：

- 範本是技能資料夾裡真的 Cargo 專案，不是貼在 Markdown 裡的程式碼。你複製的就是被編譯的那一份。
- `SKILL.md` 裡的 Rust 程式碼必須是範本檔案的原文節錄，由腳本比對。
- 版本只寫在 [`targets.json`](targets.json)；範本、文件、CI 都必須和它一致。

## 支援版本

| 項目 | 版本 |
|---|---|
| Pumpkin 伺服器 | Pumpkin 0.3.0（release `0.3.0+26.4-26.70`） |
| 插件 API crate | `pumpkin-plugin-api = "=0.3.0"` |
| 編譯目標 | `wasm32-wasip3` |
| 工具鏈 | Rust 1.97 以上（stable） |

用其他 API 版本編譯的插件會被伺服器拒絕載入，所以技能固定對應一個版本。

## 技能

| 技能 | 用途 |
|---|---|
| [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | 能編譯、能載入的最小插件專案；載入失敗的症狀、原因與修法對照表；從 0.2.x API 升級的說明 |
| [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | 用箱子介面做按鈕選單（商店、分頁、確認對話框）：只處理自己的選單、按鈕拿不走、不會重複扣款 |
| [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | 指令：子指令、別名、有型別與選填的參數、自動補全、各子指令的權限 |
| [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | 事件處理器：修改、取消或觀察事件（聊天、加入、破壞方塊），以及處理器實際的執行順序 |
| [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | 延遲與重複執行的任務：能取消、不重複啟動、不殘留 |
| [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | 重啟後還在的資料：插件資料夾的檔案、檔案權限的宣告與核准、存在玩家身上的數值 |
| [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | 建立、發放、辨識與收回物品：有標記的自訂物品、計算與移除、背包已滿 |
| [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | 讀取、放置與移除方塊，讓伺服器與玩家看到的一致：座標、更新旗標、放置後確認 |
| [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | 重啟後會還原的側邊欄計分板、標題、動作列，以及留得住、後加入玩家也看得到的 Boss 條 |
| [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | 傳送（存位置要連同世界）、生命值與飢餓值、遊戲模式、經驗與效果 |

後續規劃的技能（資料儲存、沙箱權限）通過同樣的驗證後才會列在這裡。

## 安裝

使用 [`skills`](https://github.com/vercel-labs/skills) CLI：

```sh
# 列出這個 repo 提供的技能
npx skills add MrPippi/Pumpkin-Plugin-Skills --list

# 安裝單一技能
npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup
```

也可以直接把 `skills/` 下的資料夾複製到 AI 工具的技能資料夾（Claude Code 是 `.claude/skills/`）。
每個技能都能單獨安裝，不依賴資料夾外的檔案。

不透過 AI、只想用範本時，複製 `skills/<技能>/assets/template/` 後直接編譯：

```sh
rustup target add wasm32-wasip3
cargo build --release
```

## 驗證方式

| 層級 | 腳本 | 檢查內容 |
|---|---|---|
| 靜態 | `node scripts/check-skills.mjs` | registry 與資料夾一致、frontmatter、版本與 `targets.json` 一致、Rust 程式碼區塊是範本的節錄、技能沒有引用資料夾外的檔案 |
| 編譯 | `node scripts/compile-templates.mjs` | 每個範本以 WebAssembly 目標做 release 編譯，警告視為錯誤，相依套件版本鎖定 |
| 實機 | `node scripts/runtime-check.mjs` | 下載固定版本的伺服器（核對 SHA-256），在只監聽本機的測試伺服器載入編譯好的插件，並從記錄檔判定結果 |
| 玩家（僅本機） | `node scripts/client-check.mjs` | 測試客戶端連上測試伺服器實際操作：點選單、在聊天下指令、發言、挖方塊。客戶端需要 nightly Rust，所以不在 CI 裡 |

實機檢查不看結束碼：插件載入失敗時 Pumpkin 伺服器照常啟動，結束碼仍是 0。其中一個情境是對照組，
故意放入壞掉的 `.wasm`，檢查器必須把它判定為失敗。

腳本需要 Node.js 22 以上，不需要任何 npm 套件。編譯需要 rustup 的 stable 工具鏈與上表的編譯目標。
實機檢查可在 Linux x64 與 Windows x64 執行（`targets.json` 有固定伺服器執行檔的平台）。兩者在每次變更時都會由
GitHub Actions 執行（[`skills-compile.yml`](.github/workflows/skills-compile.yml)、
[`skills-runtime.yml`](.github/workflows/skills-runtime.yml)）。

第三層驗證（比較 AI 在有、無技能時寫出的結果）在規劃中。

## 評測

[`eval/`](eval/README.md) 用來量測技能是否真的改變 AI 編碼工具的產出：同一個需求分別在有技能與沒有技能的情況下交給 agent，
再用同一套檢查在真的伺服器上評分。結果（有的話）寫在 [`eval/RESULTS.md`](eval/RESULTS.md)。

## 相關專案

- [MJP Skills](https://github.com/MrPippi/MJP-Skills)：姊妹專案，Paper（Java）插件用的技能。Paper、Spigot、Folia 請用它，不是本專案。

## 授權

[MIT](LICENSE)。範本只依賴 `pumpkin-plugin-api`（MIT OR Apache-2.0），不含 Pumpkin 伺服器（GPL-3.0）的程式碼。
