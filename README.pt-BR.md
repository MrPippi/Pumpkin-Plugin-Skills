<div align="center">

# Pumpkin Plugin Skills

**Agent Skills para plugins do [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin), em que cada template foi compilado, carregado e jogado antes de chegar até você**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-16-blue)](#catálogo-de-skills)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[English](README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · Português (BR) · [Русский](README.ru.md)

<table>
<tr>
<td align="center"><h3>16</h3>skills, cada uma com um<br>projeto Cargo completo</td>
<td align="center"><h3>223</h3>cenários em um servidor real<br>30 de servidor · 174 com jogador Java · 19 com jogador Bedrock</td>
<td align="center"><h3>21/21 vs 12/21</h3>projetos que o servidor carregou,<br>com e sem as skills</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

Depois, peça à sua ferramenta de programação com IA em linguagem simples: *"Adicione um comando /shop que abre um menu de baú de onde nada pode ser retirado."*

> [!NOTE]
> **Não oficial.** Sem afiliação nem endosso do projeto Pumpkin, da Mojang ou da Microsoft. O Pumpkin está em estágio inicial de desenvolvimento e sua API de plugins muda entre releases, por isso as skills fixam uma release: Pumpkin 0.3.1. As contagens de cenários são as da v0.12.2.

## O que os números significam

Pumpkin é o servidor de Minecraft escrito em Rust; seus plugins são componentes WebAssembly. As skills dão a uma ferramenta de programação com IA três coisas que ela não consegue descobrir de forma confiável por conta própria: a configuração de build que o servidor aceita, as chamadas da API de plugins como elas realmente se comportam e os erros que a API não reporta.

- **A diferença medida está na configuração de build.** Em nossa própria avaliação, de pequeno porte, agentes sem as skills configuraram um alvo de compilação que o servidor não carrega em 11 de 18 projetos, e em 9 de 21 em uma execução posterior com outras tarefas. Nessas duas execuções, todos os projetos escritos com as skills foram carregados; em uma terceira, 1 de 12 não foi, porque pediu uma permissão de arquivos que o servidor de teste não concede.
- **Não é um código melhor.** Depois que o alvo foi informado aos dois lados, o agente sem skills também escreveu plugins que funcionam, com cerca do dobro de turnos e de custo.
- **Amostra pequena, um modelo, nossas próprias tarefas.** Método, números, erros do avaliador e limitações estão em [`eval/RESULTS.md`](eval/RESULTS.md).

## Catálogo de skills

16 skills, todas compiladas para `wasm32-wasip3` e executadas no Pumpkin 0.3.1. O índice legível por máquina é [`skills/skills-registry.yml`](skills/skills-registry.yml).

| Categoria | Skill | O que faz |
|----------|-------|--------------|
| Projeto | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | Um projeto de plugin mínimo que compila e carrega, uma tabela de falhas de carregamento com causas e correções e notas de atualização a partir da API 0.2.x |
| GUI | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | Menus de baú com botões (loja, páginas, diálogo de confirmação) que tratam apenas os próprios cliques, não podem ser roubados e nunca cobram duas vezes |
| Comandos | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | Comandos com subcomandos, aliases, argumentos tipados e opcionais, sugestões e permissões por subcomando |
| Eventos | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | Handlers de eventos que editam, cancelam ou observam (chat, entrada, quebra de bloco), com a ordem em que os handlers realmente são executados |
| Agendador | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | Tarefas atrasadas e repetitivas que podem ser canceladas, não iniciam duas vezes e não ficam sobrando |
| Armazenamento | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | Dados que sobrevivem a uma reinicialização: arquivos na pasta de dados do plugin, a permissão de arquivo e sua aprovação, valores mantidos nos jogadores |
| Itens | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | Criar, entregar, reconhecer e recolher itens: itens personalizados marcados, contagem e remoção, inventário cheio |
| Mundo | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | Ler, colocar e remover blocos de modo que servidor e jogadores concordem: posições, flags de atualização, leitura de volta |
| Exibição | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | Scoreboard lateral cujas pontuações não são zeradas ao reconectar nem após uma reinicialização, título, action bar e uma boss bar que permanece e chega a quem entra depois |
| Jogador | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | Teletransporte (uma posição salva mantém seu mundo), vida e fome, modo de jogo, experiência e efeitos |
| Efeitos | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | Sons e partículas para um jogador ou para todos por perto, parar sons e poeira colorida, que precisa de dados extras montados à mão |
| Receitas | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | Receitas de fabricação com e sem forma, tags como ingredientes, uma receita só para jogadores com permissão e o que o servidor aceita mas ignora |
| Mobs e IA | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | Gerar mobs e conduzi-los, um animal de estimação que continua lá após reiniciar e quais objetivos de IA o servidor realmente executa |
| Mundos | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | Um mundo próprio do plugin (arena, instância): abrir e descarregar, borda, regras de jogo e horário, enviar jogadores e devolvê-los para onde estavam, também se saíram do servidor lá dentro |
| Hologramas | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | Texto flutuante com valor ao vivo, itens flutuantes que giram e caixas invisíveis que recebem cliques: colocados uma vez, reencontrados e reparados após reiniciar |
| Combate | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | Cancelar e alterar dano, PvP com acordo dos dois lados, o jogador por trás de uma flecha, abates creditados ao último atacante e o que um evento de morte não consegue fazer |

Cada skill é um `SKILL.md` com uma tabela do que o servidor realmente faz, trechos do seu template, uma checklist e um registro do que foi e do que não foi verificado. Ela é instalada sozinha e não precisa de nada fora da própria pasta.

## Como as skills são verificadas

```mermaid
flowchart LR
  S["<b>Estática</b><br>o código na documentação é<br>um trecho do template"] --> C["<b>Compilação</b><br>build de release,<br>avisos são erros"]
  C --> R["<b>Servidor</b><br>carregado na<br>release fixada"]
  R --> J["<b>Jogador Java</b><br>um cliente de teste clica,<br>digita e minera"]
  R --> B["<b>Jogador Bedrock</b><br>um cliente headless entra,<br>conversa, executa comandos"]
```

| Camada | Script | O que verifica |
|---|---|---|
| Estática | `node scripts/check-skills.mjs` | Registry e pastas coincidem, frontmatter, versões em relação a `targets.json`, blocos de código Rust são trechos do template, as skills não referenciam nada fora da própria pasta |
| Compilação | `node scripts/compile-templates.mjs` | Build de release de cada template para o alvo WebAssembly, avisos como erros, dependências travadas |
| Execução | `node scripts/runtime-check.mjs` | Baixa o servidor fixado (SHA-256 conferido), carrega os plugins compilados em um servidor de teste acessível apenas via loopback e julga a execução pelo log |
| Jogador | `node scripts/client-check.mjs` | Um cliente de teste entra no servidor de teste e joga: cliques em menus, comandos no chat, mensagens de chat, mineração de um bloco, e relata o que está segurando e o que lhe é mostrado. Precisa de Rust nightly para o cliente. Executado em Windows x64 e Linux x64 |
| Jogador Bedrock | `node scripts/bedrock-check.mjs` | Um cliente Bedrock headless entra no servidor de teste, conversa, executa comandos e relata o que lhe é enviado (chat, pontuação, títulos, boss bar, os itens de uma janela aberta). Ele não clica, não minera e não se move. Precisa do Node.js 24 e dos próprios pacotes npm (`--install`) |
| Avaliação (somente local) | `node scripts/eval-score.mjs` | O mesmo pedido feito a um agente com e sem as skills, ambos avaliados em um servidor real. Veja [`eval/`](eval/README.md) |

A verificação de execução não confia no código de saída: um servidor Pumpkin cujo plugin falhou ao carregar ainda assim inicia e sai com 0. Alguns cenários são controles negativos, como um `.wasm` quebrado de propósito, que o verificador precisa reportar como falha.

Os scripts precisam do Node.js 22 ou mais recente e de nenhum pacote npm; apenas o cliente Bedrock em [`verify/bedrock-client/`](verify/bedrock-client) os tem. A compilação precisa do rustup com a toolchain stable e o alvo acima. A verificação de execução roda em Linux x64 e Windows x64, as plataformas para as quais `targets.json` fixa um binário do servidor. No Linux, o servidor fixado precisa da glibc 2.43 ou mais recente (Ubuntu 26.04; no 24.04 ele não inicia). O GitHub Actions roda as camadas estática e de compilação a cada alteração ([`skills-compile.yml`](.github/workflows/skills-compile.yml)) e a de servidor quando mudam as skills, os scripts ou `verify/` ([`skills-runtime.yml`](.github/workflows/skills-runtime.yml)). A camada de jogador tem seu próprio workflow ([`skills-client.yml`](.github/workflows/skills-client.yml)), que roda semanalmente, sob demanda e quando o cliente de teste muda: um cenário com um jogador falha sozinho de vez em quando, por isso ele não bloqueia todas as alterações. A camada Bedrock, da mesma forma, tem [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml).

**O que não foi executado** está escrito no final de cada skill, em uma tabela que separa "jogado pelo cliente de teste" de `not run`. Nada aqui foi observado em um cliente de jogo real: as verificações leem o que o servidor envia, não o que a tela mostra.

## Instalação

Instale direto deste repositório com a [skills CLI](https://github.com/vercel-labs/skills). Ela precisa do [Node.js](https://nodejs.org) (para o `npx`) e não exige conta.

1. Na raiz do seu projeto de plugin, execute:

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. Escolha as skills a instalar. A CLI detecta suas ferramentas de IA (Claude Code, Codex, Cursor, ...), pergunta para quais delas instalar e se deve criar symlinks (recomendado) ou copiar.
3. Confira o resultado com `npx skills list`.

| Objetivo | Comando |
|------|---------|
| Listar as skills disponíveis | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| Instalar uma skill | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| Instalar todas as skills para determinadas ferramentas sem perguntas | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| Instalar para todos os projetos (por exemplo `~/.claude/skills/`) | adicione `-g` a qualquer comando `add` |
| Verificar atualizações | `npx skills check` |
| Atualizar as skills instaladas | `npx skills update` |
| Remover uma skill | `npx skills remove pumpkin-project-setup` |

As skills não se atualizam sozinhas. `npx skills check` compara o commit do Git registrado em `skills-lock.json` com o commit mais recente deste repositório, não um número de versão, então qualquer commit novo na `main` aparece como atualização.

<details>
<summary>Instalação manual</summary>

Copie as pastas em `skills/` para a pasta de onde sua ferramenta de IA carrega skills:

| Ferramenta | Caminho usual no projeto |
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
> Os caminhos das skills variam entre ferramentas e versões; consulte a documentação da sua. Muitas ferramentas também leem `.agents/skills/` como local compartilhado.

**Sua ferramenta não tem suporte a Agent Skills?** Aponte para as skills a partir do arquivo de instruções dela (`AGENTS.md`, `.cursorrules`, `.github/copilot-instructions.md`, ...):

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**Não usa nenhuma ferramenta de IA?** Copie `skills/<skill>/assets/template/` e compile:

```bash
rustup target add wasm32-wasip3
cargo build --release
```

Pedidos que correspondem a uma skill:

```text
"Crie um novo plugin do Pumpkin que o servidor realmente carregue"
"Dê um kit inicial aos novos jogadores uma única vez, mesmo após uma reinicialização"
"Mostre as moedas de cada jogador na barra lateral e mantenha-as após uma reinicialização"
```

## Compatibilidade

| Item | Suporte |
|------|-----------|
| Servidor Pumpkin | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| Crate da API de plugins | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Alvo de compilação | `wasm32-wasip3` |
| Toolchain | Rust 1.97 ou mais recente (stable) |
| Paper, Spigot, Folia, Bukkit | Não cobertos. Use o [MJP Skills](https://github.com/MrPippi/MJP-Skills), o projeto irmão para plugins Paper (Java) |
| Clientes Bedrock | Entrada, chat, comandos e pacotes de tela recebidos são executados com um cliente headless; cliques em menus, blocos e movimento não são executados, e nada foi testado com um cliente Bedrock real |

Um plugin compilado para outra versão da API é recusado pelo servidor, por isso as skills fixam uma release. As versões são escritas em um único arquivo, [`targets.json`](targets.json); templates, documentos e CI precisam concordar com ele. Vindo da API 0.2.x? Veja as notas de atualização em [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md).

## Mais

<details>
<summary><b>Como um agente usa uma skill</b></summary>

1. O agente associa seu pedido a uma skill pela descrição e pelas palavras-chave de ativação.
2. Ele lê o `SKILL.md` dessa skill: quando não usá-la, as versões fixadas, uma tabela do que o servidor realmente faz com a consequência de cada fato, trechos do template, uma checklist e o status de verificação. `examples.md` cobre outras situações.
3. Ele parte do projeto Cargo em `assets/template/`, que traz a configuração de build de que o servidor precisa (o alvo de compilação, o crate da API fixado, as dependências travadas), e o modifica para o que você pediu.
4. Tudo o que a skill marca como `not run`, `source only` ou `unverified` não foi testado aqui; trate como um ponto de partida.

</details>

<details>
<summary><b>Estrutura do repositório</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # As skills; a única cópia
│   ├── skills-registry.yml       # Índice de todas as 16 skills
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # Pelo menos duas situações
│       └── assets/template/      # Um projeto Cargo que compila sozinho
├── verify/
│   ├── runtime/scenarios.json    # Cenários de servidor, julgados pelo log do servidor
│   ├── client/                   # Cliente de teste e os cenários que precisam de um jogador
│   ├── bedrock-client/           # Cliente Bedrock headless e seus cenários
│   └── fixtures/                 # Plugins de teste: quebrados ou desatualizados de propósito, ou que testam chamadas isoladas da API
├── eval/                         # Avaliação: as mesmas tarefas com e sem as skills
├── scripts/                      # Verificação estática, build dos templates, verificação de execução, verificação com jogador, avaliação, verificação antes do lançamento
├── targets.json                  # O único lugar onde as versões são escritas
├── CHANGELOG.md
└── CLAUDE.md                     # Regras de manutenção para agentes de IA que trabalham neste repositório (chinês tradicional)
```

</details>

<details>
<summary><b>Como contribuir</b></summary>

Contribuições são bem-vindas. Para adicionar uma skill:

1. Crie `skills/<id>/` com um projeto Cargo em `assets/template/` (copie um template existente e altere `[package] name`). Ele não pertence a nenhum workspace e não tem dependências `path`; faça commit do seu `Cargo.lock`.
2. Escreva `SKILL.md` e `examples.md` (pelo menos duas situações). Procure manter o `SKILL.md` com menos de 300 linhas. Todo bloco de código `rust` precisa ser um trecho contíguo de um arquivo do template; exemplos errados são marcados com `rust,bad`.
3. Adicione a entrada em [`skills/skills-registry.yml`](skills/skills-registry.yml).
4. Adicione pelo menos um cenário em `verify/runtime/scenarios.json`, e um em `verify/client/scenarios.json` quando o comportamento precisar de um jogador. Um plugin que deve falhar vai em `verify/fixtures/<name>/`, nunca em uma skill.
5. Execute as verificações:

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. Adicione a linha à tabela de skills de cada README, atualize a contagem de skills e de cenários e descreva a mudança em `CHANGELOG.md`.

Os fatos sobre a API vêm do código-fonte do crate `pumpkin-plugin-api` fixado ou de uma execução, nunca da memória. Uma verificação que falha recebe uma causa, não uma verificação mais frouxa. As regras completas estão em [`CLAUDE.md`](CLAUDE.md).

</details>

[Avaliação](eval/RESULTS.md) · [Changelog](CHANGELOG.md) · [Regras de manutenção](CLAUDE.md)

## Licença

[MIT](LICENSE) © MrPippi. Os templates dependem apenas de `pumpkin-plugin-api` (MIT OR Apache-2.0) e não contêm código do servidor Pumpkin, que é GPL-3.0.

Este não é um produto oficial do Minecraft. Não é aprovado pela Mojang ou pela Microsoft nem associado a elas, e não tem afiliação com o projeto Pumpkin.
