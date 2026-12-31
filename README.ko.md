<div align="center">

# Pumpkin Plugin Skills

**[Pumpkin](https://github.com/Pumpkin-MC/Pumpkin) 플러그인용 Agent Skills. 모든 템플릿은 제공되기 전에 컴파일하고, 서버에 로드하고, 직접 플레이해 보았습니다**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-16-blue)](#스킬-목록)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[English](README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · 한국어 · [Español](README.es.md) · [Português (BR)](README.pt-BR.md) · [Русский](README.ru.md)

<table>
<tr>
<td align="center"><h3>16</h3>개의 스킬, 각각<br>완전한 Cargo 프로젝트 포함</td>
<td align="center"><h3>223</h3>개의 실제 서버 시나리오<br>서버 30 · Java 플레이어 174 · Bedrock 플레이어 19</td>
<td align="center"><h3>21/21 대 12/21</h3>서버가 로드한 프로젝트,<br>스킬을 쓴 경우와 쓰지 않은 경우</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

그런 다음 AI 코딩 도구에 평소 말로 요청하면 됩니다. *"아무것도 꺼낼 수 없는 상자 메뉴를 여는 /shop 명령어를 추가해 줘."*

> [!NOTE]
> **비공식 프로젝트입니다.** Pumpkin 프로젝트, Mojang, Microsoft와 제휴 관계가 없으며 이들의 보증을 받지 않았습니다. Pumpkin은 초기 개발 단계이고 플러그인 API가 릴리스마다 바뀌므로, 스킬은 하나의 릴리스인 Pumpkin 0.3.1에 고정되어 있습니다. 시나리오 수는 v0.12.2 기준입니다.

## 수치의 의미

Pumpkin은 Rust로 작성된 Minecraft 서버이며, 플러그인은 WebAssembly 컴포넌트입니다. 스킬은 AI 코딩 도구가 스스로는 안정적으로 알아내지 못하는 세 가지를 제공합니다. 서버가 받아들이는 빌드 설정, 플러그인 API 호출의 실제 동작, 그리고 API가 알려 주지 않는 실수입니다.

- **측정된 차이는 빌드 설정입니다.** 자체적으로 진행한 소규모 평가에서, 스킬이 없는 에이전트는 18개 프로젝트 중 11개에서 서버가 로드하지 않는 컴파일 타깃을 설정했고, 이후 다른 과제로 실행했을 때는 21개 중 9개에서 그랬습니다. 이 두 번의 실행에서는 스킬을 사용한 프로젝트가 모두 로드되었습니다. 세 번째 실행에서는 12개 중 1개가 로드되지 않았는데, 테스트 서버가 허용하지 않는 파일 권한을 요청했기 때문입니다.
- **코드가 더 좋아지는 것은 아닙니다.** 양쪽에 타깃을 알려 주자, 스킬이 없는 에이전트도 약 두 배의 턴과 비용을 들여 동작하는 플러그인을 작성했습니다.
- **표본이 작고, 모델은 하나이며, 과제는 자체 제작입니다.** 방법, 수치, 채점기 오류, 한계는 [`eval/RESULTS.md`](eval/RESULTS.md)에 있습니다.

## 스킬 목록

16개의 스킬은 모두 `wasm32-wasip3`용으로 컴파일하고 Pumpkin 0.3.1에서 실행했습니다. 기계가 읽을 수 있는 색인은 [`skills/skills-registry.yml`](skills/skills-registry.yml)입니다.

| 분류 | 스킬 | 기능 |
|----------|-------|--------------|
| 프로젝트 | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | 컴파일되고 로드되는 최소 플러그인 프로젝트, 로드 실패의 원인과 해결 방법 표, 0.2.x API에서의 업그레이드 안내 |
| GUI | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | 버튼이 있는 상자 메뉴(상점, 페이지, 확인 대화상자). 자기 메뉴의 클릭만 처리하고, 아이템을 빼 갈 수 없으며, 두 번 결제되지 않습니다 |
| 명령어 | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | 하위 명령어, 별칭, 타입이 있는 인자와 선택 인자, 자동 완성 제안, 하위 명령어별 권한을 갖춘 명령어 |
| 이벤트 | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | 수정, 취소, 관찰하는 이벤트 핸들러(채팅, 접속, 블록 파괴)와 핸들러의 실제 실행 순서 |
| 스케줄러 | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | 취소할 수 있고, 중복 시작되지 않으며, 남아 있지 않는 지연 작업과 반복 작업 |
| 저장소 | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | 재시작 후에도 유지되는 데이터: 플러그인 데이터 폴더의 파일, 파일 권한과 그 승인, 플레이어에 보관하는 값 |
| 아이템 | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | 아이템 생성, 지급, 식별, 회수: 표식을 붙인 커스텀 아이템, 개수 세기와 제거, 가득 찬 인벤토리 |
| 월드 | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | 서버와 플레이어가 일치하도록 블록 읽기, 배치, 제거: 좌표, 업데이트 플래그, 다시 읽어 확인하기 |
| 화면 표시 | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | 재접속이나 재시작 후에도 점수가 초기화되지 않는 사이드바 스코어보드, 타이틀, 액션 바, 계속 유지되고 나중에 접속한 플레이어에게도 보이는 보스 바 |
| 플레이어 | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | 텔레포트(저장한 위치는 월드를 함께 보존), 체력과 허기, 게임 모드, 경험치와 효과 |
| 이펙트 | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | 한 플레이어 또는 주변 모두를 위한 사운드와 파티클, 사운드 중지, 추가 데이터를 직접 만들어야 하는 색이 있는 더스트 |
| 레시피 | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | 형태가 있는 조합법과 없는 조합법, 태그를 재료로 사용, 권한이 있는 플레이어만 쓰는 조합법, 서버가 받아들이지만 무시하는 경우 |
| 몹과 AI | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | 몹 소환과 조종, 재시작 후에도 남아 있는 펫, 서버가 실제로 실행하는 AI 목표 |
| 월드 관리 | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | 플러그인 전용 월드(아레나, 인스턴스): 열기와 언로드, 경계, 게임 규칙, 시간, 플레이어를 들여보내고 원래 자리로 돌려보내기(안에서 접속을 끊은 경우 포함) |
| 홀로그램 | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | 값이 갱신되는 떠 있는 텍스트, 회전하는 아이템, 클릭을 받는 보이지 않는 상자: 한 번만 배치하고 재시작 후 다시 찾아 복구하기 |
| 전투 | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | 피해 취소와 변경, 양쪽이 동의해야 하는 PvP, 화살을 쏜 플레이어 찾기, 마지막 공격자에게 처치 기록하기, 사망 이벤트로 할 수 없는 일 |

각 스킬은 하나의 `SKILL.md`로, 서버의 실제 동작을 정리한 표, 템플릿 발췌, 체크리스트, 검증한 것과 검증하지 않은 것의 기록을 담고 있습니다. 단독으로 설치할 수 있으며 자기 폴더 밖의 것은 필요하지 않습니다.

## 스킬 검증 방법

```mermaid
flowchart LR
  S["<b>정적 검사</b><br>문서의 코드는<br>템플릿의 발췌"] --> C["<b>컴파일</b><br>릴리스 빌드,<br>경고는 오류 처리"]
  C --> R["<b>서버</b><br>고정된 릴리스에<br>로드"]
  R --> J["<b>Java 플레이어</b><br>테스트 클라이언트가 클릭,<br>입력, 채굴"]
  R --> B["<b>Bedrock 플레이어</b><br>헤드리스 클라이언트가 접속,<br>채팅, 명령어 실행"]
```

| 단계 | 스크립트 | 검사 내용 |
|---|---|---|
| 정적 검사 | `node scripts/check-skills.mjs` | 레지스트리와 폴더의 일치, frontmatter, `targets.json` 기준의 버전, Rust 코드 블록이 템플릿의 발췌인지, 스킬이 자기 폴더 밖을 참조하지 않는지 |
| 컴파일 | `node scripts/compile-templates.mjs` | 모든 템플릿을 WebAssembly 타깃으로 릴리스 빌드, 경고는 오류 처리, 의존성 버전 잠금 |
| 런타임 | `node scripts/runtime-check.mjs` | 고정된 서버를 내려받아(SHA-256 확인) 컴파일한 플러그인을 루프백 전용 테스트 서버에 로드하고, 로그로 실행 결과를 판정 |
| 플레이어 | `node scripts/client-check.mjs` | 테스트 클라이언트가 테스트 서버에 접속해 플레이합니다. 메뉴 클릭, 채팅으로 명령어 입력, 채팅 메시지, 블록 채굴을 하고, 가지고 있는 것과 화면에 전달받은 것을 보고합니다. 클라이언트에는 nightly Rust가 필요합니다. Windows x64와 Linux x64에서 실행했습니다 |
| Bedrock 플레이어 | `node scripts/bedrock-check.mjs` | 헤드리스 Bedrock 클라이언트가 테스트 서버에 접속해 채팅하고, 명령어를 실행하며, 전달받은 내용(채팅, 점수, 타이틀, 보스 바, 열린 창의 아이템)을 보고합니다. 클릭, 채굴, 이동은 하지 않습니다. Node.js 24와 자체 npm 패키지가 필요합니다(`--install`) |
| 평가(로컬 전용) | `node scripts/eval-score.mjs` | 같은 요청을 스킬이 있는 에이전트와 없는 에이전트에 주고, 둘 다 실제 서버에서 채점합니다. [`eval/`](eval/README.md)를 참고하십시오 |

런타임 검사는 종료 코드를 신뢰하지 않습니다. Pumpkin 서버는 플러그인 로드에 실패해도 그대로 시작하고 0으로 종료하기 때문입니다. 일부 시나리오는 일부러 손상시킨 `.wasm`과 같은 음성 대조군이며, 검사기는 이를 실패로 보고해야 합니다.

스크립트에는 Node.js 22 이상이 필요하고 npm 패키지는 필요하지 않습니다. [`verify/bedrock-client/`](verify/bedrock-client)의 Bedrock 클라이언트만 패키지를 사용합니다. 컴파일에는 stable 툴체인과 위의 타깃을 갖춘 rustup이 필요합니다. 런타임 검사는 `targets.json`이 서버 바이너리를 고정해 둔 플랫폼인 Linux x64와 Windows x64에서 실행됩니다. Linux에서는 고정된 서버에 glibc 2.43 이상이 필요합니다(Ubuntu 26.04, 24.04에서는 시작되지 않음). GitHub Actions는 정적 검사와 컴파일 단계를 변경이 있을 때마다 실행하고([`skills-compile.yml`](.github/workflows/skills-compile.yml)), 서버 단계는 스킬, 스크립트 또는 `verify/`가 변경될 때 실행합니다([`skills-runtime.yml`](.github/workflows/skills-runtime.yml)). 플레이어 단계는 별도의 워크플로([`skills-client.yml`](.github/workflows/skills-client.yml))가 있으며 매주, 요청 시, 테스트 클라이언트가 변경될 때 실행됩니다. 플레이어가 들어가는 시나리오는 가끔 저절로 실패하므로 모든 변경의 통과 조건으로 두지 않습니다. Bedrock 단계에도 마찬가지로 [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml)이 있습니다.

**실행하지 않은 것**은 모든 스킬의 끝에, "테스트 클라이언트로 플레이함"과 `not run`을 구분한 표로 적혀 있습니다. 여기의 어떤 것도 실제 게임 클라이언트에서 눈으로 확인하지 않았습니다. 검사는 화면에 보이는 것이 아니라 서버가 보내는 것을 읽습니다.

## 설치

[skills CLI](https://github.com/vercel-labs/skills)로 이 저장소에서 바로 설치합니다. [Node.js](https://nodejs.org)(`npx`용)가 필요하며 계정은 필요하지 않습니다.

1. 플러그인 프로젝트의 루트에서 다음을 실행합니다.

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. 설치할 스킬을 선택합니다. CLI가 AI 도구(Claude Code, Codex, Cursor, ...)를 감지해 어느 도구에 설치할지, 그리고 심볼릭 링크(권장)와 복사 중 무엇을 사용할지 묻습니다.
3. `npx skills list`로 결과를 확인합니다.

| 목적 | 명령어 |
|------|---------|
| 사용 가능한 스킬 목록 보기 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| 스킬 하나 설치 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| 지정한 도구에 모든 스킬을 질문 없이 설치 | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| 모든 프로젝트용으로 설치(예: `~/.claude/skills/`) | 아무 `add` 명령어에나 `-g` 추가 |
| 업데이트 확인 | `npx skills check` |
| 설치한 스킬 업데이트 | `npx skills update` |
| 스킬 제거 | `npx skills remove pumpkin-project-setup` |

스킬은 스스로 업데이트되지 않습니다. `npx skills check`는 버전 번호가 아니라 `skills-lock.json`에 기록된 Git 커밋을 이 저장소의 최신 커밋과 비교하므로, `main`에 새 커밋이 생기면 업데이트로 표시됩니다.

<details>
<summary>수동 설치</summary>

`skills/` 아래의 폴더를 AI 도구가 스킬을 불러오는 폴더에 복사합니다.

| 도구 | 일반적인 프로젝트 경로 |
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
> 스킬 경로는 도구와 버전에 따라 다르므로 사용하는 도구의 문서를 확인하십시오. 많은 도구가 공용 위치인 `.agents/skills/`도 읽습니다.

**사용하는 도구가 Agent Skills를 지원하지 않습니까?** 도구의 지침 파일(`AGENTS.md`, `.cursorrules`, `.github/copilot-instructions.md`, ...)에서 스킬을 가리키면 됩니다.

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**AI 도구를 전혀 사용하지 않습니까?** `skills/<skill>/assets/template/`을 복사해 빌드합니다.

```bash
rustup target add wasm32-wasip3
cargo build --release
```

스킬과 일치하는 요청의 예:

```text
"서버가 실제로 로드하는 새 Pumpkin 플러그인을 만들어 줘"
"새 플레이어에게 스타터 키트를 한 번만 지급해 줘, 재시작 후에도"
"각 플레이어의 코인을 사이드바에 표시하고 재시작 후에도 유지해 줘"
```

## 호환성

| 항목 | 지원 범위 |
|------|-----------|
| Pumpkin 서버 | Pumpkin 0.3.1 (릴리스 `0.3.1+26.4.1-26.70`) |
| 플러그인 API 크레이트 | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| 컴파일 타깃 | `wasm32-wasip3` |
| 툴체인 | Rust 1.97 이상(stable) |
| Paper, Spigot, Folia, Bukkit | 다루지 않습니다. Paper(Java) 플러그인용 자매 프로젝트인 [MJP Skills](https://github.com/MrPippi/MJP-Skills)를 사용하십시오 |
| Bedrock 클라이언트 | 접속, 채팅, 명령어, 수신한 화면 패킷은 헤드리스 클라이언트로 실행합니다. 메뉴 클릭, 블록, 이동은 실행하지 않았으며, 실제 Bedrock 클라이언트로는 아무것도 시험하지 않았습니다 |

다른 API 버전용으로 빌드한 플러그인은 서버가 거부하므로, 스킬은 하나의 릴리스에 고정되어 있습니다. 버전은 [`targets.json`](targets.json) 한 파일에 적혀 있으며, 템플릿, 문서, CI는 이와 일치해야 합니다. 0.2.x API에서 넘어오는 경우에는 [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md)의 업그레이드 안내를 참고하십시오.

## 더 보기

<details>
<summary><b>에이전트가 스킬을 사용하는 방식</b></summary>

1. 에이전트는 스킬의 설명과 트리거 키워드로 요청에 맞는 스킬을 찾습니다.
2. 해당 스킬의 `SKILL.md`를 읽습니다. 사용하지 말아야 할 경우, 고정된 버전, 서버의 실제 동작과 각 사실의 결과를 정리한 표, 템플릿 발췌, 체크리스트, 검증 상태가 담겨 있습니다. `examples.md`는 그 밖의 상황을 다룹니다.
3. 서버에 필요한 빌드 설정(컴파일 타깃, 고정된 API 크레이트, 잠긴 의존성)을 갖춘 `assets/template/`의 Cargo 프로젝트에서 시작해, 요청한 내용에 맞게 수정합니다.
4. 스킬이 `not run`, `source only`, `unverified`로 표시한 것은 여기서 시험하지 않았으므로 출발점으로만 삼으십시오.

</details>

<details>
<summary><b>저장소 구조</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # 스킬, 유일한 사본
│   ├── skills-registry.yml       # 전체 16개 스킬의 색인
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # 최소 두 가지 상황
│       └── assets/template/      # 단독으로 빌드되는 Cargo 프로젝트
├── verify/
│   ├── runtime/scenarios.json    # 서버 로그로 판정하는 서버 시나리오
│   ├── client/                   # 테스트 클라이언트와 플레이어가 필요한 시나리오
│   ├── bedrock-client/           # 헤드리스 Bedrock 클라이언트와 그 시나리오
│   └── fixtures/                 # 테스트용 플러그인: 일부러 손상시킨 것, 구버전, API 호출을 하나씩 시험하는 것
├── eval/                         # 평가: 스킬이 있을 때와 없을 때의 같은 과제
├── scripts/                      # 정적 검사, 템플릿 빌드, 런타임 검사, 플레이어 검사, 평가, 릴리스 전 검사
├── targets.json                  # 버전을 적는 유일한 곳
├── CHANGELOG.md
└── CLAUDE.md                     # 이 저장소에서 작업하는 AI 에이전트를 위한 유지보수 규칙(번체 중국어)
```

</details>

<details>
<summary><b>기여하기</b></summary>

기여를 환영합니다. 스킬을 추가하려면 다음과 같이 합니다.

1. `assets/template/` 아래에 Cargo 프로젝트가 있는 `skills/<id>/`를 만듭니다(기존 템플릿을 복사하고 `[package] name`을 변경합니다). 이 프로젝트는 어떤 워크스페이스에도 속하지 않고 `path` 의존성이 없어야 하며, `Cargo.lock`도 커밋합니다.
2. `SKILL.md`와 `examples.md`(최소 두 가지 상황)를 작성합니다. `SKILL.md`는 300줄 미만을 목표로 합니다. 모든 `rust` 코드 블록은 템플릿 파일의 연속된 발췌여야 하며, 잘못된 예시는 `rust,bad`로 표시합니다.
3. [`skills/skills-registry.yml`](skills/skills-registry.yml)에 항목을 추가합니다.
4. `verify/runtime/scenarios.json`에 시나리오를 하나 이상 추가하고, 동작에 플레이어가 필요하면 `verify/client/scenarios.json`에도 하나를 추가합니다. 반드시 실패해야 하는 플러그인은 `verify/fixtures/<name>/`에 두며, 스킬 안에는 절대 넣지 않습니다.
5. 검사를 실행합니다.

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. 모든 README의 스킬 표에 행을 추가하고, 스킬 수와 시나리오 수를 갱신하며, `CHANGELOG.md`에 변경 내용을 적습니다.

API에 관한 사실은 고정된 `pumpkin-plugin-api` 크레이트의 소스나 실제 실행에서 가져오며, 기억에 의존하지 않습니다. 검사가 실패하면 검사를 느슨하게 만들지 않고 원인을 찾습니다. 전체 규칙은 [`CLAUDE.md`](CLAUDE.md)에 있습니다.

</details>

[평가](eval/RESULTS.md) · [변경 이력](CHANGELOG.md) · [유지보수 규칙](CLAUDE.md)

## 라이선스

[MIT](LICENSE) © MrPippi. 템플릿은 `pumpkin-plugin-api`(MIT OR Apache-2.0)에만 의존하며, GPL-3.0인 Pumpkin 서버의 코드는 포함하지 않습니다.

공식 Minecraft 제품이 아닙니다. Mojang 또는 Microsoft의 승인을 받지 않았고 관련이 없으며, Pumpkin 프로젝트와도 제휴 관계가 없습니다.
