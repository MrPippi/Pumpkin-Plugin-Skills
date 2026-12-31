# CLAUDE.md

本檔是維護這個 repo 時的規則（給 Claude Code 與其他 AI 編碼工具）。

## 這個專案是什麼

Pumpkin Plugin Skills：給 **Pumpkin 插件開發者**用的 Agent Skills（開放的 `SKILL.md` 格式，不限 Claude）。
Pumpkin 是用 Rust 寫的 Minecraft 伺服器，插件編譯成 WebAssembly 元件。

價值是**範本都經過編譯和實機驗證**。不重寫官方文件，不寫語言教學。非官方專案。

參考專案是 [MJP Skills](https://github.com/MrPippi/MJP-Skills)（Paper 插件）。沿用它的三層驗證與「技能可單獨安裝」；
刻意不沿用：雙份技能資料夾同步、從 Markdown 抽程式碼編譯、網站。

## 目錄

```
Pumpkin-Plugin-Skills/
├── CLAUDE.md                     ← 本檔（繁體中文）
├── README.md / README.<語言>.md  ← 英文是原文；zh-TW、zh-CN、ja、ko、es、pt-BR、ru 是翻譯，結構逐段相同
├── CHANGELOG.md
├── LICENSE                       ← MIT
├── targets.json                  ← 版本的唯一來源
├── skills/                       ← 技能只有這一份
│   ├── skills-registry.yml       ← 技能清單的唯一來源
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           ← 至少 2 個情境
│       └── assets/template/      ← 可獨立編譯的 Cargo 專案（Cargo.toml、Cargo.lock、.cargo/config.toml、src/）
├── verify/
│   ├── runtime/scenarios.json    ← 實機情境（只看伺服器記錄）
│   ├── client/                   ← 測試客戶端（azalea，需要 nightly）與 scenarios.json（需要玩家操作的情境）
│   ├── bedrock-client/           ← Bedrock 測試客戶端（自己的 npm 套件）與 scenarios.json
│   └── fixtures/<name>/          ← 測試用插件（故意寫壞、用舊版 API，或逐一試 API 呼叫的探測插件），是獨立 Cargo 專案，不屬於任何技能
├── eval/                         ← 技能評測：tasks/<id>/task.json、README.md、RESULTS.md
├── scripts/                      ← Node.js .mjs，不加 npm 套件
│   ├── check-skills.mjs          ← 靜態檢查（含每份 README 的技能表、技能數量、情境數量與版本，CHANGELOG 最新一筆，評測任務清單）
│   ├── release-check.mjs         ← 發布前檢查（需要網路）；見「發布」
│   ├── compile-templates.mjs     ← 編譯範本
│   ├── runtime-check.mjs         ← 實機檢查
│   ├── client-check.mjs          ← 玩家情境檢查（CI 在每週、手動、測試客戶端或其執行腳本變更時跑）
│   ├── bedrock-check.mjs         ← Bedrock 玩家情境檢查
│   ├── eval-generate.mjs         ← 評測：讓 agent 解題（會花錢，未經確認不要執行）
│   ├── eval-score.mjs            ← 評測：評分與 --self-test（不啟動 agent）
│   ├── lib/                      ← 共用模組
│   └── tests/                    ← lib 的單元測試（node:test）
└── .github/                      ← workflows/skills-compile.yml、skills-runtime.yml、skills-client.yml、skills-bedrock.yml（權限唯讀）、dependabot.yml
```

`.cache/`（下載的伺服器、共用的 Cargo target）不進版控。

## 版本

目前版本寫在 `targets.json`，其他地方不可自行決定版本：

| 項目 | 值 |
|---|---|
| Pumpkin release | `0.3.1+26.4.1-26.70` |
| Bedrock 協定（只有 Bedrock 測試客戶端用） | `1.26.70`（`bedrock.version`） |
| 插件 API | `pumpkin-plugin-api = "=0.3.0"` |
| 編譯目標 | `wasm32-wasip3` |
| Rust | Rust 1.97 以上，stable |

升級版本時：先改 `targets.json`（含伺服器執行檔的 SHA-256），再改範本、文件，三個腳本全部通過才算完成。
文件中刻意提到其他版本的那一行（例如升級說明）在行內加 `<!-- not-current -->`，檢查會略過該行。

`verify/fixtures/old-api` 刻意鎖定舊版（`targets.json` 的 `legacy`：API `=0.2.1`、目標 `wasm32-wasip2`），用來驗證伺服器會拒絕舊插件。 <!-- not-current -->
只有 `legacy.usedBy` 列出的資料夾可以用舊版，而且必須剛好是 `legacy` 的版本；其他素材與範本一律照目前版本檢查。

## 常用指令

```sh
node --test "scripts/tests/*.test.mjs"   # 腳本的單元測試
node scripts/check-skills.mjs            # 靜態檢查，不需要 Rust
node scripts/release-check.mjs           # 發布前；需要網路，不會發布任何東西
node scripts/compile-templates.mjs       # 需要 rustup stable 與 targets.json 的編譯目標
node scripts/runtime-check.mjs           # Linux x64（glibc 2.43 以上）或 Windows x64；先跑過 compile-templates
node scripts/client-check.mjs --build    # 玩家情境；--build 會編譯 verify/client（需要它的 nightly 工具鏈）
node scripts/client-check.mjs --part=2/6 # 只跑六份中的第二份；CI 用六台機器各跑一份，一台一次只跑一個情境（機器太忙時玩家會失敗）
node scripts/bedrock-check.mjs --install  # Bedrock 玩家情境；Node 24；--install 在 verify/bedrock-client 跑 npm ci
```

## 關鍵規則（Key Invariants）

1. **技能自給自足**：每個技能能單獨安裝（`npx skills add ... --skill <id>` 只複製該資料夾）。技能內不可用 `../`
   或提到 `scripts/`、`verify/`、`targets.json` 這些只存在於本 repo 的路徑。共用內容寧可在各技能重複，也不建立共用資料夾。
2. **registry 是技能清單的唯一來源**：`skills/` 下每個資料夾都要登錄，反之亦然。還沒寫完的技能不登錄，也不建立空資料夾或空檔案。
3. **範本是真的 Cargo 專案**：放在 `assets/` 下，不屬於任何 workspace，沒有 `path` 相依，複製到任何地方都能單獨編譯。
   `Cargo.lock` 一併提交，編譯使用 `--locked`。
4. **`rust` 程式碼區塊必須是範本檔案的連續節錄**（整行相同、含縮排）。要改程式碼就改範本，再把節錄貼回文件。
   錯誤示範用 `rust,bad` 標記，不比對。沒有其他 `rust,xxx` 標記。
5. **版本一致**：範本、技能文件、README、本檔、workflow 出現的版本都要和 `targets.json` 相同。
6. **語言**：`SKILL.md` 與 `examples.md` 內文用英文（含程式碼註解）；frontmatter `description`、registry 的
   `description` 與 `trigger_keywords`、`SKILL.md` 的 `## Triggers` 中英並陳。本檔與 `README.zh-TW.md` 用繁體中文。
7. **授權界線**：Pumpkin 伺服器是 GPL-3.0，插件 API crate 是 MIT OR Apache-2.0。範本只能依賴 API crate，
   不可複製伺服器原始碼（包含記錄訊息以外的任何程式碼片段）。
8. **不憑記憶寫 API**：一律查 `pumpkin-plugin-api` 該版本的 crate 原始碼或官方文件。查不到或沒實測的內容，
   在文件中標明（`not run`、`source only`、`unverified`）。
9. **測試失敗要找原因**：不可放寬檢查、刪掉情境或改預期值來讓它通過。

## README

- `README.md`（英文）是原文，其他語言是它的翻譯：章節、表格、程式碼區塊、連結逐段相同，只翻譯文字。改 README 時先改英文，再同步每一份翻譯，不可只改其中幾份。
- zh-TW 以外的翻譯由 AI 產生，沒有母語者校對過。
- 開頭的情境數量（伺服器／Java 玩家／Bedrock 玩家）和旁邊註明的版本是寫死的：`verify/` 的情境數或 registry 的 `version` 變動時，每份 README 都要改。
- `check-skills.mjs` 對每份 README 檢查技能表、技能數量、情境數量與版本號；文字敘述與翻譯本身不檢查，發布前要人工讀過（見「發布」）。

## SKILL.md 結構

```markdown
---
name: <skill-id>                 ← 必須等於資料夾名稱
description: "中文說明。English description with trigger phrases."
---

# 標題
## Purpose
## Triggers                      ← 觸發關鍵字中英並列（內文唯一可出現中文的段落）
## When not to use
## Versions
## Inputs
## （技能本體：檔案、指令、對照表…）
```

篇幅以 300 行內為目標（超過會警告，超過 500 行算錯誤）。模型本來就懂的 Rust 基礎不寫；
只寫這個平台特有、容易出錯、經過驗證的事。

## 新增技能

1. 建立 `skills/<id>/`，在 `assets/` 下放可編譯的 Cargo 專案（從既有範本複製，改 `[package] name`）。
2. 寫 `SKILL.md`、`examples.md`；`rust` 區塊從範本節錄。
3. 在 `skills/skills-registry.yml` 加一筆（`id`、`version`、`status: active`、`category`、`description`、
   `skill_file`、`examples_file`、`templates`、`inputs`、`outputs`、`tags`、`trigger_keywords`）。
   版面規則見 `scripts/lib/registry.mjs` 開頭；觸發關鍵字不可與其他技能重複。
4. 在 `verify/runtime/scenarios.json` 加至少一個情境，驗證範本在真的伺服器上的行為。
   需要「故意失敗」的插件時放 `verify/fixtures/<name>/`，不可放技能的 `assets/`（那會跟著技能安裝到使用者的專案）。
5. 三個腳本都通過後，更新每份 README 的技能表、`CHANGELOG.md`，並把 registry 的 `version`、`updated` 往上調。

## 實機檢查的設計

- 伺服器依 `targets.json` 從 GitHub release 下載，核對 SHA-256 後才執行，快取在 `.cache/server/`。
- 每個情境用全新的暫存目錄、`127.0.0.1` 上的空閒連接埠；關閉 Bedrock、區網廣播、遙測、更新檢查。
- **不看結束碼**：插件載入失敗時伺服器照常啟動、結束碼仍是 0。判定依據是移除 ANSI 色碼後的記錄檔
  （`Failed to load plugin` 等）與 `plugins` 指令的輸出。
- `"verdict": "fail"` 的情境是對照組：檢查器必須回報指定的插件失敗才算通過，用來證明檢查器真的抓得到。
- 情境的 `restart`（`commands`、`expect`）會在同一個資料夾再啟動一次伺服器，用來驗證資料在重啟後還在。
- 逾時會結束伺服器程序並印出完整記錄。
- 插件 API 的 GameTest 註冊與模擬玩家在目前版本回傳 `not implemented`，不可拿來設計測試。

## 玩家情境檢查（client-check）

- 需要玩家操作才能驗證的行為（選單點擊、玩家下指令、聊天、挖方塊）寫在 `verify/client/scenarios.json`，由 `verify/client/` 的測試客戶端執行；
  客戶端的情境寫在 `verify/client/src/scenarios.rs`，只用 azalea 的高階 API，不手寫協定封包。
  唯一例外是 `mobs.rs` 的 `right_click`（右鍵點實體）：azalea 的 `entity_interact` 固定把主手的封包送兩次，和原版不同，所以自己送 `ServerboundInteract`。
- 伺服器以離線模式啟動（`online_mode = false`、`encryption = false`），只監聽 `127.0.0.1`。
- Bedrock 客戶端是另一套，見下面的「Bedrock 檢查」；Java 玩家情境的伺服器一律關閉 Bedrock。
- 客戶端需要 nightly（`verify/client/rust-toolchain.toml` 固定日期）。nightly 自己的 `cargo` 在開發機上會卡住不動
  （試過兩個日期），所以 `--build` 用 stable 的 `cargo` 搭配 nightly 的 `rustc`，並移除 `RUSTUP_TOOLCHAIN`
  （azalea 的 build script 靠它判斷是否 nightly）。不要直接在 `verify/client` 下 `cargo build`。
- azalea 是 git 相依，固定到 `main` 的一個 commit（`verify/client/Cargo.toml` 的 `rev`）：crates.io 上的版本只會講 Minecraft 26.4 的協定（778），
  目前的 Pumpkin release 是 26.4.1（779），協定不合時伺服器直接斷線、每個情境都逾時。crates.io 出了支援該協定的版本就換回固定版本號。
  升級 Pumpkin 時先比對伺服器啟動記錄的 `Protocol <n>` 與 azalea 的 `PROTOCOL_VERSION`。
- 在 Windows x64 與 Linux x64（WSL）跑過。0.3.1 的 Linux 執行檔需要 glibc 2.43：Ubuntu 24.04 上每個情境都是「伺服器沒啟動」，要用 26.04。CI 是獨立的 `skills-client.yml`：每週一次、手動觸發、測試客戶端或其執行腳本變更時才跑，
  不掛在每次技能變更上（玩家情境偶爾會自己失敗）。Linux 上把 repo 複製到 Linux 檔案系統再跑，不要直接用 `/mnt/` 下的工作目錄：
  `.cache/` 的編譯輸出不能讓兩個平台共用。技能文件的「Verification status」表要如實區分
  「測試客戶端跑過」與 `not run`。
- 通用情境 `chat`：依序說出 `say` 的每一行（`/` 開頭是指令，`~40` 表示等 40 tick），收到的訊息印成 `CLIENT CHAT ...`。
  情境可用 `output`（必須出現）、`absent`（不可出現）、`log`（伺服器記錄必須出現）、`rootToml`（`pumpkin.toml` 最上層設定）、
  `pumpkinToml`（附加在 `pumpkin.toml` 後面）、`rejoin`（同一位玩家再加入；`restart: true` 會先重啟伺服器，各次的樣式只比對該次的記錄）。
- 客戶端在收到 ready 訊號後才印聊天訊息：玩家加入當下送出的訊息看不到，要用伺服器記錄驗證。
- 通用情境 `inventory`：同 `chat`，結束時把玩家持有的每一格印成 `CLIENT OWNS <物品> x<數量>`。
- 選單情境（`menu-op`、`drag-carried`、`buy-and-count`，見 `verify/client/src/menu_ops.rs`）把地上看得到的物品印成 `CLIENT DROPPED <物品> x<count>`。
  世界本身偶爾會掉物品，斷言要指名物品種類，不可用「地上沒有任何物品」。物品有沒有移動，一律看之後重開的選單（內容由伺服器送出），不看客戶端點擊時的預測。
- 通用情境 `column`：同 `chat`，結束時印出玩家起始位置東邊兩格、由腳的高度往上 8 格客戶端看到的方塊（`CLIENT COLUMN +<dy> <方塊>`）。
- 通用情境 `state`：同 `chat`，結束時印出玩家相對起始位置移動了多少（`CLIENT STATE moved <dx> <dy> <dz>`，重生點每個世界不同，所以不印絕對座標）、
  生命值、飢餓值、等級（`CLIENT STATE health ... food ... level ...`）與遊戲模式（`CLIENT STATE mode ...`）。
  最後印絕對座標 `CLIENT STATE at <x> <y> <z>`：只有固定世界種子下、或傳送到固定座標之後才能拿來比對。
- 合成與熔煉情境（`verify/client/src/craft.rs`）：`craft`（玩家自己的 2x2）與 `craft-table`（3x3，測試腳本先放工作台）的 `say` 裡唯一含逗號的一行是格子
  （由左到右、由上到下，`-` 是空格，`gravel*2` 表示放兩個），它前後的行照 `chat` 說出；第一行可寫 `take left|number|drop` 換掉預設的 shift 點擊。
  印出 `CLIENT CRAFT offers <物品>|nothing`、`CLIENT CRAFT then offers ...`（拿完之後的產物格）與 `CLIENT OWNS ...`。
  `smelt` 的三行是熔爐種類、材料、燃料，印出 `CLIENT SMELT result ...`；斷言「沒有作用」時一定要有原版配方的對照情境。要開工作台或熔爐的情境設 `spawn_protection = 0`。
- 生物情境 `mobs`（`verify/client/src/mobs.rs`）：同 `chat`，另外 `!see` 印出 20 格內看得到的生物（`CLIENT SEES <n> mob(s)`，再每隻一行：種類、座標、`name=`、`baby`、`sheared` 等），
  `!click` 右鍵、`!hit` 攻擊最近的一隻（伺服器只接受約 4 格內）。`!click` 照原版 26.4.1 客戶端：主手、副手各送一次，
  點 `Interaction` 或村民只送主手（上鞍的豬、手持飼料也該如此，沒有模擬）；升級版本時要重新確認。
  玩家剛從很遠處傳送回來時客戶端的位置還沒更新，`!see` 會是 0 隻：先再傳送一次（`/mob aside`）再看。
  `health` 只有伺服器送過才準，沒送過時一律是 1.0，不要拿來斷言。生物會自己走動：要比對座標就先 `clear`、`halt`（或 `freeze`）。
- 客戶端從加入那一刻起，把伺服器送來的畫面內容印成 `CLIENT SHOW ...`（計分板目標、顯示欄位、分數、標題、副標題、動作列、Tab 列表、Boss 條），以及狀態效果（`CLIENT SHOW effect <效果> amplifier <n> for <ticks> ticks`、`... removed`）、
  飛行能力（`CLIENT SHOW abilities flying=<bool> can_fly=<bool>`）、隊伍（`CLIENT SHOW team <名稱> added|changed|removed|joined by|left by ...`）、
  所在世界（`CLIENT SHOW world <dimension>`，加入與每次換世界）與 Tab 列表名稱（`CLIENT SHOW listname <玩家> = <名稱>`；
  更新封包不帶玩家名稱，所以 `<玩家>` 可能是空的，名稱被清掉時不會印任何東西）。
  音效與粒子也一樣：`CLIENT SHOW sound <音效> in <分類> at <x> <y> <z> volume <v> pitch <p> seed <n>`、`CLIENT SHOW entity sound ...`、
  `CLIENT SHOW sound stopped name <名稱> in <分類>`、`CLIENT SHOW particles <粒子> x<數量> at <x> <y> <z> spread ... speed <s> far=<bool>`。
  配方書是 `CLIENT SHOW recipe book <n> entries replace=<bool> ending with <最後四筆>`（插件的配方排在最後；總數每個版本不同，不要拿來斷言）。
  世界邊界是 `CLIENT SHOW border <原直徑> -> <新直徑> around <x> <z>`（加入與每次換世界）、`... border set to <直徑>`、`... border moves <從> -> <到> in <時間>`，天氣是 `CLIENT SHOW weather StartRaining|StopRaining`。
  世界裡的生物也會發出音效，斷言要指名音效與座標（先 `tp` 到固定位置）。
  這是讀取收到的封包，不是手寫封包；它不代表畫面實際長相。
- 玩家情境的世界種子固定（`scripts/lib/client-run.mjs` 的 `WORLD_SEED`）：隨機種子下玩家有時重生在海裡（一直漂動，永遠等不到靜止）
  或樹旁（預期是空氣的格子有樹葉），同一個種子必定重現。要重現某次執行用環境變數 `PUMPKIN_TEST_SEED`。
  需要空曠位置的情境仍先 `setblock` 一塊平台再 `tp` 過去。
- 重生點保護（預設半徑 16）會在事件之前擋下非 OP 的破壞，也擋下非 OP 開箱子（伺服器回 `<玩家> is under spawn protection`）；測方塊事件或要開箱子的情境要設 `spawn_protection = 0`。
- 跑整套時把輸出存檔再篩選：失敗情境的完整記錄只印一次，被 `grep` 濾掉就沒了。
- 物品 id 一律不寫 `minecraft:` 前綴：伺服器回報的 key 沒有前綴，`Inventory::count_item` 遇到有前綴的 id 會找不到。

- `verify/fixtures/state-probe/` 是探測插件，不是對照組，必須能載入（`verify/runtime/scenarios.json` 的 `state-probe-loads`）：
  `/probe <群組> <動作>` 每個指令只做一件 API 呼叫並回報伺服器看到的結果，用來驗證範本沒有指令可操作的行為
  （效果、飛行、隊伍、Tab 列表、地獄往返、生命值與經驗、計分板邊界情況、`fx` 群組的音效與粒子）。傳送前要先 `load_chunk` 再鋪平台：
  在未載入的區塊放方塊不會有任何效果。
- `verify/fixtures/recipe-probe/` 同樣是探測插件：載入時為每個疑問註冊一個配方並記錄回傳值，`/recipes late|names|deny|count` 是遊戲中的操作。
- `verify/fixtures/mob-probe/` 同樣是探測插件：`/mob floor` 在 y=199 鋪一塊平台並把玩家傳過去，其餘 `/mob <動作>` 對最後生成的生物做一件 API 呼叫；也用來把寵物範本的玩家帶到各個位置。
- `verify/fixtures/world-probe/` 同樣是探測插件：`/world <動作>` 對 `room` 這個世界或主世界做一件 API 呼叫；`holes` 數世界範本的地板缺了幾格，
  `stone` 數評測題 `event-world` 的平台有幾格石頭。
  在沒有玩家的世界放方塊之前要先 `set_chunk_force_loaded`，只 `load_chunk` 的話伺服器有時會先把區塊卸載，方塊就消失了。
- `verify/fixtures/display-probe/` 同樣是探測插件：`/show <動作>` 對平台上的展示實體做一件 API 呼叫。`!see` 對展示實體另外印出文字、背景、物品或方塊、
  `billboard`、縮放、位移、旋轉、補間時間與方框大小；`!click Interaction`、`!hit Interaction` 指名最近的那一種實體。
- `verify/fixtures/combat-probe/` 把一場戰鬥的事件依序寫進伺服器記錄（`event damage`、`event by-entity`、`event push`、`event player-death` 等），
  `/fight <模式>` 決定之後怎麼改這些事件，`/fight hard` 讓下一擊造成 100 點傷害。
  `event damage` 記錄的是探測插件收到的值：Linux 上插件的載入順序不固定，範本可能已經先改過。要斷言傷害用 `event last damage`（所有插件處理完之後的值）。
  放了兩個插件的情境，斷言要兩種載入順序都成立；`EventPriority` 不影響順序。
- 需要兩位玩家的情境用 `guest`（`{ client, say }`）：第二個客戶端叫 `guest`，在 `setup` 之前加入，印出的行以 `GUEST` 開頭。兩邊各跑各的，只能用 `~<tick>` 對時；
  被打的人會被擊退到打不到的地方，要連打時先傳送回來。`!throw <種類>` 朝目標丟出手上的物品，目標要在 4 格以外，太近會變成右鍵點擊它。
- 客戶端每次收到生命值都會印 `CLIENT SHOW health <生命> food <飢餓>`。

## Bedrock 檢查（bedrock-check）

- 情境在 `verify/bedrock-client/scenarios.json`，客戶端是同一資料夾的 `client.mjs`。只做加入、聊天、下指令、印出伺服器送到畫面的內容；
  客戶端自己組的封包只有 `text` 與 `command_request`。收到音效或粒子封包時會印 `CLIENT SHOW sound ...`／`CLIENT SHOW particles ...`（目前版本的伺服器從沒送過）。**不做**選單點擊、方塊操作、移動（需要手寫遊戲封包），Bedrock 表單也沒測。
  沒有用真正的 Bedrock 客戶端試過，不代表畫面實際長相。
- 版本：`bedrock-protocol` 3.62.0、`@roamhq/wrtc` 0.10.0（`package.json` 固定版本、提交 lockfile），Node 24 以上；協定版本寫在 `targets.json` 的 `bedrock.version`。
- 傳輸是 NetherNet（WebRTC），不是 RakNet。預設的純 JavaScript 後端（werift）連不上（逾時），必須用 `wrtc`。
- npm 套件只限 `verify/bedrock-client/`；`scripts/` 不 import 任何套件，客戶端是子程序。該資料夾的 `.npmrc` 設 `ignore-scripts=true`：
  安裝時不執行任何套件的腳本（`wrtc` 用預先編譯的二進位）。`overrides` 把 `cmake-js` 固定到 9.0.0 以移除舊版 `tar`／`axios`／`unzipper`
  （它只在從原始碼編譯 `raknet-native` 時用到，這裡從不執行）。剩下的 `npm audit` 中度警告來自 `prismarine-auth` 的 `uuid`，只用到 `v4`。
- 探索伺服器不用 `bedrock-protocol` 的 `ping()`：它一定會載入 `raknet-native`，改用 NetherNet 傳輸直接探索。
- 伺服器設定：Bedrock 開啟、`online_mode = false`、`authentication.enabled = false`、`[networking.bedrock.nethernet] address = "127.0.0.1:<埠>"`。
  **`[networking.bedrock] address` 不是這個鍵**：會被忽略，伺服器改聽 `0.0.0.0`。記錄裡出現 `0.0.0.0` 時情境直接失敗。
  客戶端（不是伺服器）的 WebRTC 會在本機各網路介面開 UDP socket。
- 區網探索埠 7551 寫死在伺服器裡：情境只能一個接一個跑，埠被占用時腳本直接報錯。
- NetherNet 在同一個埠上同時用 TCP 與 UDP，埠要兩者都空著（Windows 會保留一段段的 TCP 埠，只查 UDP 時偶爾綁定失敗，
  伺服器照常啟動、客戶端只會探索逾時）。記錄出現 `Failed to bind Bedrock` 時情境直接失敗。
- `say` 的行：聊天、`/指令`、`~tick`、`?樣式`（等到某一行輸出符合，10 秒內沒有就失敗）。指令失敗時 Bedrock 玩家收到的是
  翻譯鍵 `%commands.generic.syntax [訊息]`。
- `BEDROCK_PACKETS=1` 會印出每個封包（除錯用）。
- CI 是獨立的 `skills-bedrock.yml`：每週、手動、客戶端或執行腳本變更時。

## 評測（eval）

- `eval-generate.mjs` 每次執行都會啟動付費的 `claude -p` 工作階段（預設 14 任務 × 2 條件 × 3 次 = 84 次）。
  **未經使用者明確同意不可執行**；`--dry-run` 只列出清單，可以隨時跑。
- `eval-score.mjs --self-test` 不花錢：用參考解答（技能範本改名，或任務的 `reference/`）驗證評分器，
  並確認未解的起始專案會被判失敗。改了任務、評分器或範本之後都要跑。
- 兩個條件只能差在有沒有技能：全新資料夾（repo 之外）、只允許 `cargo`、不載入使用者設定、hook、plugin、MCP。
  產生腳本會從逐字稿開頭讀回實際載入了什麼，有其他東西混入的那一次標為 `contaminated`，不計分。
- `eval-score.mjs --self-test --tasks a,b` 只評指定任務；環境變數 `PUMPKIN_EVAL_TARGET_DIR` 換掉共用的 cargo target 資料夾，
  同時跑兩個評分時各用各的（每次編譯前會刪掉該套件的 `.wasm`，共用會互相刪）。
- 任務的每個檢查都要有「犯錯版本」的證據：照技能文件警告的錯誤寫一份解答，它必須能編譯、能載入、通過其他檢查，只在這個檢查失敗。
  沒有任何犯錯版本會失敗的檢查等於沒測，不要加。犯錯版本放在 repo 之外，不提交。
- 任務可用的額外欄位：`reference`（參考解答資料夾，沒有時用技能範本改名）、`pumpkinTomlFile`（agent 要寫給伺服器管理員的設定檔，
  測試伺服器直接附加這個檔案啟動，用行為判定而不是比對文字）、情境的 `with`（一起載入的 `verify/fixtures/` 輔助插件，
  只用來把玩家帶到題目要的情況，例如去地獄；題目不提它）。
- 題目只描述要驗證的行為與評分器需要的固定名稱（插件名 `eval-plugin`、指令、格子），不可提示作法、版本或常見錯誤。
- 結果如實寫進 `eval/RESULTS.md`，包含失敗與「技能沒有差別」的任務。無技能組全部通過時，先檢討題目，不要再加技能。

## 發布

每次發布前都要確認文件符合現況。順序：

1. `main` 上跑 `node scripts/release-check.mjs` 與「常用指令」的檢查。前者檢查：工作目錄乾淨且等於 `origin/main`、版本還沒有 tag、
   每個 workflow 在 `main` 上最近一次通過且之後相關檔案沒變、文件連結有效，並列出固定版本是否有更新的發布。
2. 逐項讀完它印出的「To be read by hand」清單：腳本查不出來的是文字敘述（例如「每個技能都有…」「只測過…」「等到…就換回」）。
   範圍是每份 README、本檔、`eval/README.md`、每個 `SKILL.md` 的驗證狀態，以及腳本開頭的說明。
3. 把發現告訴使用者。有不符的先開 PR 修正並合併，再從第 1 步重來；沒修的不可發布。
4. 使用者同意後才發布：tag `v<registry 的 version>`，內容取自 `CHANGELOG.md` 中上次發布之後的每一筆。

文件裡新發現一種過時方式時，能用腳本判斷的加進 `check-skills.mjs`，不能的加進 `release-check.mjs` 的清單。

## Git

- 預設分支 `main`。Commit 訊息用英文祈使句（`feat: add ...`、`fix: ...`、`docs: ...`）。
- 未經確認不要 push、建立 GitHub repo 或發布。
- Workflow 裡的 action 固定到完整 commit SHA，行尾註明版本（`# v1.2.3`）；`check-skills.mjs` 會檢查，Dependabot 每週提出更新。
