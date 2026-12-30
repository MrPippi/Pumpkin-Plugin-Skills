<div align="center">

# Pumpkin Plugin Skills

**[Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) プラグイン向けの Agent Skills です。すべてのテンプレートは、お手元に届く前にコンパイル、読み込み、プレイまで行っています**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-17-blue)](#スキル一覧)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[English](README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · 日本語 · [한국어](README.ko.md) · [Español](README.es.md) · [Português (BR)](README.pt-BR.md) · [Русский](README.ru.md)

<table>
<tr>
<td align="center"><h3>17</h3>スキル。それぞれに<br>完全な Cargo プロジェクト付き</td>
<td align="center"><h3>227</h3>実際のサーバーで実行するシナリオ<br>サーバー 30 · Java プレイヤー 177 · Bedrock プレイヤー 20</td>
<td align="center"><h3>21/21 対 12/21</h3>サーバーが読み込めたプロジェクト数<br>(スキルあり / なし)</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

あとは、お使いの AI コーディングツールに普段の言葉で依頼してください。例:*"Add a /shop command that opens a chest menu where nothing can be taken out."*

> [!NOTE]
> **非公式です。** Pumpkin プロジェクト、Mojang、Microsoft とは提携関係になく、これらの承認も受けていません。Pumpkin は開発初期段階にあり、プラグイン API はリリースごとに変わるため、スキルは 1 つのリリース Pumpkin 0.3.1 に固定しています。シナリオ数は v0.12.0 時点のものです。

## 数字の意味

Pumpkin は Rust で書かれた Minecraft サーバーで、そのプラグインは WebAssembly コンポーネントです。スキルは、AI コーディングツールが自力では確実に見つけられない 3 つのものを提供します。サーバーが受け付けるビルド設定、プラグイン API の呼び出しの実際の挙動、そして API が報告しない間違いです。

- **測定された差はビルド設定にあります。** 私たちの小規模な評価では、スキルなしのエージェントは 18 件中 11 件のプロジェクトで、サーバーが読み込まないコンパイルターゲットを設定しました。後に別のタスクで実施した回では 21 件中 9 件でした。スキルありの場合は、すべてのプロジェクトが読み込まれました。
- **コードが良くなるわけではありません。** 双方にターゲットを伝えると、スキルなしのエージェントも動作するプラグインを書きました。ただし、ターン数とコストは約 2 倍でした。
- **サンプルは少数、モデルは 1 つ、タスクは自作です。** 方法、数値、採点側の誤り、限界は [`eval/RESULTS.md`](eval/RESULTS.md) にあります。

## スキル一覧

全 17 スキル。いずれも `wasm32-wasip3` 向けにコンパイルし、Pumpkin 0.3.1 で実行しています。機械可読の索引は [`skills/skills-registry.yml`](skills/skills-registry.yml) です。

| カテゴリ | スキル | 内容 |
|----------|-------|--------------|
| プロジェクト | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | コンパイルと読み込みができる最小のプラグインプロジェクト、読み込み失敗の原因と対処の表、0.2.x API からの移行メモ |
| GUI | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | ボタン付きのチェストメニュー (ショップ、ページ、確認ダイアログ)。自分のクリックだけを処理し、アイテムを抜き取られず、二重に請求しません |
| コマンド | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | サブコマンド、エイリアス、型付き引数と省略可能な引数、入力候補、サブコマンドごとの権限を備えたコマンド |
| イベント | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | 編集、キャンセル、監視を行うイベントハンドラー (チャット、参加、ブロック破壊) と、ハンドラーが実際に実行される順序 |
| スケジューラー | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | キャンセルでき、二重に開始せず、残り続けない遅延タスクと繰り返しタスク |
| ストレージ | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | 再起動後も残るデータ:プラグインのデータフォルダー内のファイル、ファイル権限とその承認、プレイヤーに保持する値 |
| アイテム | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | アイテムの作成、付与、識別、回収:目印を付けたカスタムアイテム、個数の確認と削除、インベントリが満杯の場合 |
| ワールド | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | サーバーとプレイヤーの認識が一致するブロックの読み取り、設置、削除:座標、更新フラグ、読み戻し |
| 表示 | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | 再参加や再起動でスコアがリセットされないサイドバーのスコアボード、タイトル、アクションバー、表示され続けて後から参加した人にも届くボスバー |
| プレイヤー | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | テレポート (保存した位置はワールドも保持します)、体力と空腹度、ゲームモード、経験値と効果 |
| エフェクト | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | 1 人のプレイヤーまたは近くの全員に向けたサウンドとパーティクル、サウンドの停止、追加データを自分で組み立てる必要がある色付きダスト |
| レシピ | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | 定形・不定形のクラフトレシピ、材料としてのタグ、権限のあるプレイヤー専用のレシピ、サーバーが受け付けても無視するもの |
| モブと AI | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | モブの召喚と操作、再起動後も残るペット、サーバーが実際に実行する AI ゴール |
| ワールド管理 | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | プラグイン専用のワールド（アリーナ、インスタンス）:開く、アンロードする、境界、ゲームルール、時刻、プレイヤーを送り込んで元の場所へ戻す（中でログアウトした場合も） |
| ホログラム | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | 値が更新される浮遊テキスト、回転する浮遊アイテム、クリックを受け取る見えない箱:一度だけ設置し、再起動後に見つけ直して修復する |
| 戦闘 | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | ダメージの取り消しと変更、双方が同意したときだけの PvP、矢を放ったプレイヤーの特定、最後の攻撃者へのキル記録、死亡イベントではできないこと |
| プラグイン間通信 | [`pumpkin-plugin-messaging`](skills/pumpkin-plugin-messaging/SKILL.md) | ショップと銀行のように、あるプラグインから別のプラグインを使う:取り決め、問い合わせできる相手、読み込み順、拒否とクラッシュの見分け方 |

各スキルは 1 つの `SKILL.md` で、サーバーの実際の挙動をまとめた表、テンプレートの抜粋、チェックリスト、検証したことと検証していないことの記録を含みます。単独でインストールでき、そのフォルダーの外にあるものは必要ありません。

## スキルの検証方法

```mermaid
flowchart LR
  S["<b>静的チェック</b><br>ドキュメントのコードは<br>テンプレートの抜粋"] --> C["<b>コンパイル</b><br>リリースビルド、<br>警告はエラー扱い"]
  C --> R["<b>サーバー</b><br>固定したリリースに<br>読み込む"]
  R --> J["<b>Java プレイヤー</b><br>テストクライアントが<br>クリック、入力、採掘"]
  R --> B["<b>Bedrock プレイヤー</b><br>ヘッドレスクライアントが参加し、<br>チャットとコマンドを実行"]
```

| レイヤー | スクリプト | 確認内容 |
|---|---|---|
| 静的 | `node scripts/check-skills.mjs` | レジストリとフォルダーの一致、frontmatter、`targets.json` に対するバージョン、Rust コードブロックがテンプレートの抜粋であること、スキルがフォルダー外を参照していないこと |
| コンパイル | `node scripts/compile-templates.mjs` | すべてのテンプレートの WebAssembly ターゲット向けリリースビルド。警告はエラー扱いで、依存関係はロックします |
| 実機 | `node scripts/runtime-check.mjs` | 固定したサーバーをダウンロードし (SHA-256 を照合)、コンパイルしたプラグインをループバック専用のテストサーバーに読み込み、ログから結果を判定します |
| プレイヤー | `node scripts/client-check.mjs` | テストクライアントがテストサーバーに参加してプレイします:メニューのクリック、チャット欄でのコマンド、チャットメッセージ、ブロックの採掘を行い、所持しているものと画面に送られたものを報告します。クライアントには nightly の Rust が必要です。Windows x64 と Linux x64 で実行しています |
| Bedrock プレイヤー | `node scripts/bedrock-check.mjs` | ヘッドレスの Bedrock クライアントがテストサーバーに参加し、チャットとコマンドを実行して、送られた内容 (チャット、スコア、タイトル、ボスバー、開いたウィンドウのアイテム) を報告します。クリック、採掘、移動はしません。Node.js 24 と専用の npm パッケージが必要です (`--install`) |
| 評価 (ローカルのみ) | `node scripts/eval-score.mjs` | 同じ依頼をスキルありとなしのエージェントに与え、両方を実際のサーバーで採点します。[`eval/`](eval/README.md) を参照してください |

実機チェックは終了コードを信用しません。プラグインの読み込みに失敗した Pumpkin サーバーも、起動はして終了コード 0 で終了するためです。一部のシナリオは対照群 (意図的に壊した `.wasm` など) で、チェッカーはこれを失敗として報告しなければなりません。

スクリプトには Node.js 22 以降が必要で、npm パッケージは使いません。npm パッケージを持つのは [`verify/bedrock-client/`](verify/bedrock-client) の Bedrock クライアントだけです。コンパイルには、stable ツールチェーンと上記のターゲットを入れた rustup が必要です。実機チェックは、`targets.json` がサーバーバイナリを固定しているプラットフォームである Linux x64 と Windows x64 で動作します。 Linux では、固定しているサーバーに glibc 2.43 以降が必要です (Ubuntu 26.04。24.04 では起動しません)。最初の 3 レイヤーは、変更のたびに GitHub Actions で実行されます ([`skills-compile.yml`](.github/workflows/skills-compile.yml)、[`skills-runtime.yml`](.github/workflows/skills-runtime.yml))。プレイヤーのレイヤーには専用のワークフロー ([`skills-client.yml`](.github/workflows/skills-client.yml)) があり、毎週、手動実行時、テストクライアントの変更時に実行します。プレイヤーが参加するシナリオはときどき単独で失敗するため、すべての変更の通過条件にはしていません。Bedrock のレイヤーにも同様に [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml) があります。

**実行していない項目**は各スキルの末尾に、「テストクライアントでプレイ済み」と `not run` を分けた表で記載しています。実際のゲームクライアントで確認した項目はありません。チェックが読み取るのはサーバーが送る内容であり、画面の表示ではありません。

## インストール

[skills CLI](https://github.com/vercel-labs/skills) を使って、このリポジトリから直接インストールします。(`npx` のために) [Node.js](https://nodejs.org) が必要ですが、アカウントは不要です。

1. プラグインプロジェクトのルートで実行します。

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. インストールするスキルを選びます。CLI はお使いの AI ツール (Claude Code、Codex、Cursor など) を検出し、どのツール向けにインストールするか、シンボリックリンク (推奨) とコピーのどちらにするかを尋ねます。
3. `npx skills list` で結果を確認します。

| 目的 | コマンド |
|------|---------|
| 利用できるスキルを一覧表示 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| スキルを 1 つインストール | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| 指定したツールに全スキルを確認なしでインストール | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| 全プロジェクト向けにインストール (例:`~/.claude/skills/`) | 任意の `add` コマンドに `-g` を追加 |
| 更新を確認 | `npx skills check` |
| インストール済みのスキルを更新 | `npx skills update` |
| スキルを削除 | `npx skills remove pumpkin-project-setup` |

スキルは自動では更新されません。`npx skills check` はバージョン番号ではなく、`skills-lock.json` に記録された Git コミットとこのリポジトリの最新コミットを比較するため、`main` に新しいコミットがあれば更新ありと表示されます。

<details>
<summary>手動インストール</summary>

`skills/` 以下のフォルダーを、お使いの AI ツールがスキルを読み込むフォルダーにコピーします。

| ツール | 一般的なプロジェクト内パス |
|------|--------------------|
| Claude Code | `.claude/skills/` |
| OpenAI Codex, Gemini CLI | `.agents/skills/` |
| Cursor | `.cursor/skills/` |
| GitHub Copilot | `.github/skills/` |

```bash
git clone https://github.com/MrPippi/Pumpkin-Plugin-Skills.git
mkdir -p .claude/skills
cp -r Pumpkin-Plugin-Skills/skills/pumpkin-* .claude/skills/   # adjust the target for your tool
```

</details>

> [!NOTE]
> スキルのパスはツールやバージョンによって異なります。お使いのツールのドキュメントを確認してください。多くのツールは、共有の場所として `.agents/skills/` も読み込みます。

**お使いのツールが Agent Skills に対応していない場合は?** 指示ファイル (`AGENTS.md`、`.cursorrules`、`.github/copilot-instructions.md` など) からスキルを参照させてください。

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**AI ツールをまったく使わない場合は?** `skills/<skill>/assets/template/` をコピーしてビルドしてください。

```bash
rustup target add wasm32-wasip3
cargo build --release
```

スキルに一致する依頼の例:

```text
"サーバーが実際に読み込める Pumpkin プラグインを新規作成して"
"新規プレイヤーにスターターキットを一度だけ配って。再起動後も一度だけで"
"各プレイヤーのコインをサイドバーに表示して、再起動後も保持して"
```

## 互換性

| 項目 | 対応 |
|------|-----------|
| Pumpkin サーバー | Pumpkin 0.3.1 (リリース `0.3.1+26.4.1-26.70`) |
| プラグイン API クレート | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| コンパイルターゲット | `wasm32-wasip3` |
| ツールチェーン | Rust 1.97 以降 (stable) |
| Paper、Spigot、Folia、Bukkit | 対象外です。Paper (Java) プラグイン向けの姉妹プロジェクト [MJP Skills](https://github.com/MrPippi/MJP-Skills) を利用してください |
| Bedrock クライアント | 参加、チャット、コマンド、受信した画面関連パケットはヘッドレスクライアントで実行しています。メニューのクリック、ブロック操作、移動は実行しておらず、実際の Bedrock クライアントでは何も試していません |

別の API バージョン向けにビルドしたプラグインはサーバーに拒否されるため、スキルは 1 つのリリースに固定しています。バージョンは 1 つのファイル [`targets.json`](targets.json) に記述し、テンプレート、ドキュメント、CI はこれと一致しなければなりません。0.2.x API から移行する場合は、[`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) の移行メモを参照してください。

## その他

<details>
<summary><b>エージェントがスキルを使う流れ</b></summary>

1. エージェントは、説明文とトリガーキーワードをもとに、依頼に一致するスキルを選びます。
2. そのスキルの `SKILL.md` を読みます:使うべきでない場面、固定したバージョン、サーバーの実際の挙動とそれぞれの影響をまとめた表、テンプレートの抜粋、チェックリスト、検証状況です。`examples.md` ではそのほかの状況を扱っています。
3. `assets/template/` の Cargo プロジェクトを出発点にします。これにはサーバーが必要とするビルド設定 (コンパイルターゲット、固定した API クレート、ロックした依存関係) が含まれており、依頼内容に合わせて変更します。
4. スキルで `not run`、`source only`、`unverified` とされている項目は、ここではテストしていません。出発点として扱ってください。

</details>

<details>
<summary><b>リポジトリ構成</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # スキル本体。コピーはこれだけ
│   ├── skills-registry.yml       # 全 17 スキルの索引
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # 2 つ以上の状況
│       └── assets/template/      # 単独でビルドできる Cargo プロジェクト
├── verify/
│   ├── runtime/scenarios.json    # サーバーシナリオ。サーバーログで判定
│   ├── client/                   # テストクライアントと、プレイヤーが必要なシナリオ
│   ├── bedrock-client/           # ヘッドレス Bedrock クライアントとそのシナリオ
│   └── fixtures/                 # 意図的に壊したプラグインや古いプラグイン (対照群)
├── eval/                         # 評価:同じタスクをスキルありとなしで実行
├── scripts/                      # 静的チェック、テンプレートのビルド、実機チェック、プレイヤーチェック、評価
├── targets.json                  # バージョンを記述する唯一の場所
├── CHANGELOG.md
└── CLAUDE.md                     # このリポジトリで作業する AI エージェント向けの保守ルール (繁体字中国語)
```

</details>

<details>
<summary><b>コントリビューション</b></summary>

コントリビューションを歓迎します。スキルを追加する手順は次のとおりです。

1. `skills/<id>/` を作成し、`assets/template/` に Cargo プロジェクトを置きます (既存のテンプレートをコピーして `[package] name` を変更します)。このプロジェクトはどのワークスペースにも属さず、`path` 依存関係を持ちません。`Cargo.lock` もコミットしてください。
2. `SKILL.md` と `examples.md` (2 つ以上の状況) を書きます。`SKILL.md` は 300 行未満を目安にしてください。すべての `rust` コードブロックは、テンプレートファイルの連続した抜粋でなければなりません。誤った例には `rust,bad` を付けます。
3. [`skills/skills-registry.yml`](skills/skills-registry.yml) にエントリーを追加します。
4. `verify/runtime/scenarios.json` にシナリオを 1 つ以上追加し、挙動の確認にプレイヤーが必要な場合は `verify/client/scenarios.json` にも 1 つ追加します。失敗しなければならないプラグインは `verify/fixtures/<name>/` に置き、スキルの中には決して置かないでください。
5. チェックを実行します。

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. すべての README のスキル表に行を追加し、スキル数を更新して、変更内容を `CHANGELOG.md` に記載します。

API に関する事実は、固定した `pumpkin-plugin-api` クレートのソースか実行結果に基づきます。記憶には頼りません。失敗したチェックは原因を突き止め、チェックを緩めることはしません。ルールの全文は [`CLAUDE.md`](CLAUDE.md) にあります。

</details>

[評価](eval/RESULTS.md) · [変更履歴](CHANGELOG.md) · [保守ルール](CLAUDE.md)

## ライセンス

[MIT](LICENSE) © MrPippi。テンプレートが依存するのは `pumpkin-plugin-api` (MIT OR Apache-2.0) だけで、GPL-3.0 である Pumpkin サーバーのコードは含みません。

Minecraft の公式製品ではありません。Mojang および Microsoft の承認を受けておらず、両社とは関係ありません。Pumpkin プロジェクトとも提携していません。
