<div align="center">

# Pumpkin Plugin Skills

**Agent Skills для плагинов [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin): каждый шаблон скомпилирован, загружен и проверен в игре до того, как попал к вам**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-17-blue)](#каталог-навыков)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[English](README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português (BR)](README.pt-BR.md) · Русский

<table>
<tr>
<td align="center"><h3>17</h3>навыков, у каждого<br>полный проект Cargo</td>
<td align="center"><h3>229</h3>сценариев на настоящем сервере<br>32 серверных · 177 с игроком Java · 20 с игроком Bedrock</td>
<td align="center"><h3>21/21 vs 12/21</h3>проектов загружено сервером,<br>с навыками и без них</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

Затем попросите свой ИИ-инструмент для программирования обычными словами: *«Добавь команду /shop, открывающую меню-сундук, из которого ничего нельзя забрать».*

> [!NOTE]
> **Неофициальный проект.** Не связан с проектом Pumpkin, Mojang или Microsoft и не одобрен ими. Pumpkin находится на ранней стадии разработки, и API плагинов меняется от релиза к релизу, поэтому навыки закреплены за одним релизом: Pumpkin 0.3.1. Количество сценариев указано для v0.12.0.

## Что означают эти цифры

Pumpkin — это сервер Minecraft, написанный на Rust; его плагины — это компоненты WebAssembly. Навыки дают ИИ-инструменту для программирования три вещи, которые он не может надёжно выяснить сам: настройки сборки, которые принимает сервер, то, как на самом деле ведут себя вызовы API плагинов, и ошибки, о которых API не сообщает.

- **Измеренная разница — в настройках сборки.** В нашей небольшой оценке агенты без навыков указали цель компиляции, которую сервер не загружает, в 11 из 18 проектов, а в более позднем прогоне на других задачах — в 9 из 21. С навыками загрузились все проекты.
- **Это не более качественный код.** Когда обеим сторонам сообщали цель компиляции, агент без навыков тоже писал работающие плагины — примерно за вдвое большее число ходов и вдвое большую стоимость.
- **Малая выборка, одна модель, наши собственные задачи.** Метод, цифры, ошибки проверяющего и ограничения описаны в [`eval/RESULTS.md`](eval/RESULTS.md).

## Каталог навыков

17 навыков, все скомпилированы под `wasm32-wasip3` и запущены на Pumpkin 0.3.1. Машиночитаемый указатель — [`skills/skills-registry.yml`](skills/skills-registry.yml).

| Категория | Навык | Что делает |
|----------|-------|--------------|
| Проект | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | Минимальный проект плагина, который компилируется и загружается, таблица ошибок загрузки с причинами и исправлениями и заметки о переходе с API 0.2.x |
| GUI | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | Меню-сундуки с кнопками (магазин, страницы, диалог подтверждения), которые обрабатывают только свои клики, из которых нельзя ничего украсть и которые никогда не списывают дважды |
| Команды | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | Команды с подкомандами, псевдонимами, типизированными и необязательными аргументами, подсказками и правами на каждую подкоманду |
| События | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | Обработчики событий, которые изменяют, отменяют или наблюдают (чат, вход, разрушение блока), с порядком, в котором обработчики выполняются на самом деле |
| Планировщик | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | Отложенные и повторяющиеся задачи, которые можно отменить, которые не запускаются дважды и не остаются висеть |
| Хранение | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | Данные, переживающие перезапуск: файлы в папке данных плагина, разрешение на файлы и его одобрение, значения, хранящиеся на игроках |
| Предметы | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | Создание, выдача, распознавание и изъятие предметов: помеченные пользовательские предметы, подсчёт и удаление, полный инвентарь |
| Мир | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | Чтение, установка и удаление блоков так, чтобы сервер и игроки видели одно и то же: позиции, флаги обновления, обратное чтение |
| Отображение | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | Боковой скорборд, очки которого не обнуляются при повторном входе и после перезапуска, заголовок, action bar и боссбар, который не исчезает и появляется у вошедших позже |
| Игрок | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | Телепортация (сохранённая позиция помнит свой мир), здоровье и голод, игровой режим, опыт и эффекты |
| Эффекты | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | Звуки и частицы для одного игрока или для всех поблизости, остановка звуков и цветная пыль, которой нужны собранные вручную дополнительные данные |
| Рецепты | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | Рецепты крафта с формой и без, теги как ингредиенты, рецепт только для игроков с правом и то, что сервер принимает, но игнорирует |
| Мобы и ИИ | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | Создание мобов и управление ими, питомец, который остаётся после перезапуска, и какие цели ИИ сервер действительно выполняет |
| Миры | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | Собственный мир плагина (арена, инстанс): открытие и выгрузка, граница, игровые правила и время, отправка игроков туда и обратно на прежнее место, даже если они вышли с сервера внутри |
| Голограммы | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | Парящий текст с обновляемым значением, вращающиеся предметы и невидимые области для кликов: ставятся один раз, после перезапуска находятся снова и восстанавливаются |
| Бой | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | Отмена и изменение урона, PvP по согласию обеих сторон, игрок, выпустивший стрелу, убийства на счёт последнего нападавшего и чего не может событие смерти |
| Связь между плагинами | [`pumpkin-plugin-messaging`](skills/pumpkin-plugin-messaging/SKILL.md) | Один плагин использует другой, например магазин и банк: договор, кто может спрашивать, порядок загрузки и как отличить отказ от сбоя |

Каждый навык — это один `SKILL.md` с таблицей того, что сервер делает на самом деле, фрагментами его шаблона, чек-листом и записью о том, что было и что не было проверено. Он устанавливается отдельно и не требует ничего за пределами своей папки.

## Как проверяются навыки

```mermaid
flowchart LR
  S["<b>Статика</b><br>код в документации —<br>фрагмент шаблона"] --> C["<b>Компиляция</b><br>release-сборка,<br>предупреждения — это ошибки"]
  C --> R["<b>Сервер</b><br>загрузка в<br>закреплённый релиз"]
  R --> J["<b>Игрок Java</b><br>тестовый клиент кликает,<br>печатает и копает"]
  R --> B["<b>Игрок Bedrock</b><br>клиент без графики заходит,<br>пишет в чат, выполняет команды"]
```

| Уровень | Скрипт | Что проверяет |
|---|---|---|
| Статика | `node scripts/check-skills.mjs` | Реестр и папки совпадают, frontmatter, соответствие версий `targets.json`, блоки кода Rust — фрагменты шаблона, навыки не ссылаются ни на что за пределами своей папки |
| Компиляция | `node scripts/compile-templates.mjs` | Release-сборка каждого шаблона под цель WebAssembly, предупреждения как ошибки, зафиксированные зависимости |
| Запуск | `node scripts/runtime-check.mjs` | Скачивает закреплённый сервер (с проверкой SHA-256), загружает скомпилированные плагины на тестовый сервер, доступный только по loopback, и оценивает прогон по его журналу |
| Игрок | `node scripts/client-check.mjs` | Тестовый клиент заходит на тестовый сервер и играет: клики в меню, команды в чате, сообщения в чат, добыча блока — и сообщает, что у него в инвентаре и что ему показано. Клиенту нужен nightly Rust. Запускалось на Windows x64 и Linux x64 |
| Игрок Bedrock | `node scripts/bedrock-check.mjs` | Клиент Bedrock без графики заходит на тестовый сервер, пишет в чат, выполняет команды и сообщает, что ему прислано (чат, счёт, заголовки, боссбар, предметы открытого окна). Он не кликает, не копает и не двигается. Нужны Node.js 24 и собственные npm-пакеты (`--install`) |
| Оценка (только локально) | `node scripts/eval-score.mjs` | Один и тот же запрос даётся агенту с навыками и без них, оба результата оцениваются на настоящем сервере. См. [`eval/`](eval/README.md) |

Проверка запуска не доверяет коду завершения: сервер Pumpkin, у которого не загрузился плагин, всё равно запускается и завершается с кодом 0. Некоторые сценарии — это отрицательные контроли, например намеренно повреждённый `.wasm`, о которых проверяющий обязан сообщить как о сбое.

Скриптам нужен Node.js 22 или новее и не нужны npm-пакеты; они есть только у клиента Bedrock в [`verify/bedrock-client/`](verify/bedrock-client). Для компиляции нужен rustup с тулчейном stable и указанной выше целью. Проверка запуска работает на Linux x64 и Windows x64 — платформах, для которых `targets.json` закрепляет бинарный файл сервера. На Linux закреплённому серверу нужна glibc 2.43 или новее (Ubuntu 26.04; на 24.04 он не запускается). Первые три уровня запускаются в GitHub Actions при каждом изменении ([`skills-compile.yml`](.github/workflows/skills-compile.yml), [`skills-runtime.yml`](.github/workflows/skills-runtime.yml)). У уровня с игроком есть отдельный workflow ([`skills-client.yml`](.github/workflows/skills-client.yml)), который запускается еженедельно, по запросу и при изменении тестового клиента: сценарий с игроком время от времени падает сам по себе, поэтому он не блокирует каждое изменение. У уровня Bedrock точно так же есть [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml).

**Что не запускалось**, записано в конце каждого навыка, в таблице, отделяющей «сыграно тестовым клиентом» от `not run`. Ничего из описанного здесь не смотрели на настоящем игровом клиенте: проверки читают то, что отправляет сервер, а не то, что видно на экране.

## Установка

Устанавливайте прямо из этого репозитория с помощью [skills CLI](https://github.com/vercel-labs/skills). Нужен [Node.js](https://nodejs.org) (для `npx`); учётная запись не нужна.

1. В корне проекта вашего плагина выполните:

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. Выберите навыки для установки. CLI определяет ваши ИИ-инструменты (Claude Code, Codex, Cursor, ...), спрашивает, для каких из них устанавливать и создавать ли символические ссылки (рекомендуется) или копировать.
3. Проверьте результат командой `npx skills list`.

| Задача | Команда |
|------|---------|
| Показать доступные навыки | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| Установить один навык | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| Установить все навыки для заданных инструментов без вопросов | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| Установить для всех проектов (например, в `~/.claude/skills/`) | добавьте `-g` к любой команде `add` |
| Проверить обновления | `npx skills check` |
| Обновить установленные навыки | `npx skills update` |
| Удалить навык | `npx skills remove pumpkin-project-setup` |

Навыки не обновляются сами. `npx skills check` сравнивает Git-коммит, записанный в `skills-lock.json`, с самым новым коммитом этого репозитория, а не номер версии, поэтому любой новый коммит в `main` отображается как обновление.

<details>
<summary>Ручная установка</summary>

Скопируйте папки из `skills/` в папку, из которой ваш ИИ-инструмент загружает навыки:

| Инструмент | Обычный путь в проекте |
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
> Пути к навыкам различаются в разных инструментах и версиях; сверьтесь с документацией своего. Многие инструменты также читают `.agents/skills/` как общее расположение.

**Ваш инструмент не поддерживает Agent Skills?** Укажите на навыки из его файла инструкций (`AGENTS.md`, `.cursorrules`, `.github/copilot-instructions.md`, ...):

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**Вообще нет ИИ-инструмента?** Скопируйте `skills/<skill>/assets/template/` и соберите:

```bash
rustup target add wasm32-wasip3
cargo build --release
```

Запросы, подходящие под навыки:

```text
"Создай новый плагин Pumpkin, который сервер действительно загружает"
"Выдавай новым игрокам стартовый набор один раз, в том числе после перезапуска"
"Показывай монеты каждого игрока на боковой панели и сохраняй их после перезапуска"
```

## Совместимость

| Компонент | Поддерживается |
|------|-----------|
| Сервер Pumpkin | Pumpkin 0.3.1 (релиз `0.3.1+26.4.1-26.70`) |
| Крейт API плагинов | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Цель компиляции | `wasm32-wasip3` |
| Тулчейн | Rust 1.97 или новее (stable) |
| Paper, Spigot, Folia, Bukkit | Не охвачены. Используйте [MJP Skills](https://github.com/MrPippi/MJP-Skills) — родственный проект для плагинов Paper (Java) |
| Клиенты Bedrock | Вход, чат, команды и получаемые пакеты экрана проверяются клиентом без графики; клики в меню, блоки и перемещение не запускались, и ничего не пробовали на настоящем клиенте Bedrock |

Плагин, собранный под другую версию API, сервер отклоняет, поэтому навыки закреплены за одним релизом. Версии записаны в одном файле, [`targets.json`](targets.json); шаблоны, документы и CI должны ему соответствовать. Переходите с API 0.2.x? См. заметки о переходе в [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md).

## Дополнительно

<details>
<summary><b>Как агент использует навык</b></summary>

1. Агент подбирает навык под ваш запрос по его описанию и ключевым словам-триггерам.
2. Он читает `SKILL.md` этого навыка: когда его не стоит использовать, закреплённые версии, таблицу того, что сервер делает на самом деле, с последствиями каждого факта, фрагменты шаблона, чек-лист и статус проверки. `examples.md` разбирает другие ситуации.
3. Он начинает с проекта Cargo в `assets/template/`, где уже есть настройки сборки, нужные серверу (цель компиляции, закреплённый крейт API, зафиксированные зависимости), и изменяет его под ваш запрос.
4. Всё, что навык помечает как `not run`, `source only` или `unverified`, здесь не тестировалось; считайте это отправной точкой.

</details>

<details>
<summary><b>Структура репозитория</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # Навыки; единственная копия
│   ├── skills-registry.yml       # Указатель всех 17 навыков
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # Минимум две ситуации
│       └── assets/template/      # Проект Cargo, собирающийся самостоятельно
├── verify/
│   ├── runtime/scenarios.json    # Серверные сценарии, оцениваются по журналу сервера
│   ├── client/                   # Тестовый клиент и сценарии, требующие игрока
│   ├── bedrock-client/           # Клиент Bedrock без графики и его сценарии
│   └── fixtures/                 # Намеренно сломанные или устаревшие плагины (отрицательные контроли)
├── eval/                         # Оценка: одни и те же задачи с навыками и без них
├── scripts/                      # Статическая проверка, сборка шаблонов, проверка запуска, проверка с игроком, оценка
├── targets.json                  # Единственное место, где записаны версии
├── CHANGELOG.md
└── CLAUDE.md                     # Правила сопровождения для ИИ-агентов, работающих в этом репозитории (традиционный китайский)
```

</details>

<details>
<summary><b>Участие в разработке</b></summary>

Мы рады вашему вкладу. Чтобы добавить навык:

1. Создайте `skills/<id>/` с проектом Cargo в `assets/template/` (скопируйте существующий шаблон и измените `[package] name`). Он не входит ни в один workspace и не имеет `path`-зависимостей; закоммитьте его `Cargo.lock`.
2. Напишите `SKILL.md` и `examples.md` (минимум две ситуации). Старайтесь уложить `SKILL.md` менее чем в 300 строк. Каждый блок кода `rust` должен быть непрерывным фрагментом файла шаблона; неправильные примеры помечаются `rust,bad`.
3. Добавьте запись в [`skills/skills-registry.yml`](skills/skills-registry.yml).
4. Добавьте хотя бы один сценарий в `verify/runtime/scenarios.json` и один в `verify/client/scenarios.json`, если для поведения нужен игрок. Плагин, который должен завершаться сбоем, кладётся в `verify/fixtures/<name>/`, но никогда не в навык.
5. Запустите проверки:

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. Добавьте строку в таблицу навыков каждого README, обновите количество навыков и опишите изменение в `CHANGELOG.md`.

Сведения об API берутся из исходного кода закреплённого крейта `pumpkin-plugin-api` или из запуска, но никогда по памяти. Если проверка не проходит, нужно найти причину, а не ослаблять проверку. Полные правила — в [`CLAUDE.md`](CLAUDE.md).

</details>

[Оценка](eval/RESULTS.md) · [Список изменений](CHANGELOG.md) · [Правила сопровождения](CLAUDE.md)

## Лицензия

[MIT](LICENSE) © MrPippi. Шаблоны зависят только от `pumpkin-plugin-api` (MIT OR Apache-2.0) и не содержат кода сервера Pumpkin, который распространяется под GPL-3.0.

Это не официальный продукт Minecraft. Не одобрен Mojang или Microsoft и не связан с ними, а также не связан с проектом Pumpkin.
