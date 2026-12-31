<div align="center">

# Pumpkin Plugin Skills

**Agent Skills para plugins de [Pumpkin](https://github.com/Pumpkin-MC/Pumpkin), en las que cada plantilla se compiló, se cargó y se jugó antes de llegar a ti**

[![Pumpkin 0.3.1](https://img.shields.io/badge/Pumpkin-0.3.1-e67e22)](https://github.com/Pumpkin-MC/Pumpkin)
[![Rust 1.97+](https://img.shields.io/badge/Rust-1.97%2B-orange)](https://www.rust-lang.org)
[![Skills](https://img.shields.io/badge/skills-16-blue)](#catálogo-de-skills)
[![Agent Skills](https://img.shields.io/badge/format-Agent%20Skills-8a63d2)](https://agentskills.io)
[![Skills compile](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-compile.yml)
[![Skills runtime](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml/badge.svg)](https://github.com/MrPippi/Pumpkin-Plugin-Skills/actions/workflows/skills-runtime.yml)
[![License: MIT](https://img.shields.io/github/license/MrPippi/Pumpkin-Plugin-Skills)](LICENSE)

[English](README.md) · [繁體中文](README.zh-TW.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · Español · [Português (BR)](README.pt-BR.md) · [Русский](README.ru.md)

<table>
<tr>
<td align="center"><h3>16</h3>skills, cada una con un<br>proyecto Cargo completo</td>
<td align="center"><h3>223</h3>escenarios en un servidor real<br>30 de servidor · 174 con jugador Java · 19 con jugador Bedrock</td>
<td align="center"><h3>21/21 vs 12/21</h3>proyectos que el servidor cargó,<br>con y sin las skills</td>
</tr>
</table>

</div>

```bash
npx skills add MrPippi/Pumpkin-Plugin-Skills
```

Después, pídele lo que necesites a tu herramienta de programación con IA con tus propias palabras: *«Añade un comando /shop que abra un menú de cofre del que no se pueda sacar nada».*

> [!NOTE]
> **No oficial.** Sin afiliación ni respaldo del proyecto Pumpkin, Mojang o Microsoft. Pumpkin está en una fase temprana de desarrollo y su API de plugins cambia entre versiones, así que las skills fijan una sola versión: Pumpkin 0.3.1. Las cifras de escenarios corresponden a v0.12.2.

## Qué significan las cifras

Pumpkin es el servidor de Minecraft escrito en Rust; sus plugins son componentes WebAssembly. Las skills le dan a una herramienta de programación con IA tres cosas que no puede averiguar por sí sola de forma fiable: la configuración de compilación que el servidor acepta, las llamadas de la API de plugins tal como se comportan en realidad y los errores de los que la API no informa.

- **La diferencia medida está en la configuración de compilación.** En nuestra propia evaluación, de pequeño tamaño, los agentes sin las skills configuraron un objetivo de compilación que el servidor no carga en 11 de 18 proyectos, y en 9 de 21 en una ejecución posterior con otras tareas. En esas dos ejecuciones se cargaron todos los proyectos escritos con las skills; en una tercera, 1 de 12 no se cargó, porque pedía un permiso de archivos que el servidor de pruebas no concede.
- **No se trata de mejor código.** Una vez que a ambas partes se les indicó el objetivo, el agente sin skills también escribió plugins que funcionaban, con aproximadamente el doble de turnos y de coste.
- **Muestra pequeña, un solo modelo, tareas propias.** El método, las cifras, los errores del evaluador y las limitaciones están en [`eval/RESULTS.md`](eval/RESULTS.md).

## Catálogo de skills

16 skills, todas compiladas para `wasm32-wasip3` y ejecutadas en Pumpkin 0.3.1. El índice legible por máquina es [`skills/skills-registry.yml`](skills/skills-registry.yml).

| Categoría | Skill | Qué hace |
|----------|-------|--------------|
| Proyecto | [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md) | Un proyecto de plugin mínimo que compila y se carga, una tabla de fallos de carga con sus causas y soluciones, y notas de actualización desde la API 0.2.x |
| GUI | [`pumpkin-menu-gui`](skills/pumpkin-menu-gui/SKILL.md) | Menús de cofre con botones (tienda, páginas, diálogo de confirmación) que gestionan solo sus propios clics, no se pueden saquear y nunca cobran dos veces |
| Comandos | [`pumpkin-commands`](skills/pumpkin-commands/SKILL.md) | Comandos con subcomandos, alias, argumentos tipados y opcionales, sugerencias y permisos por subcomando |
| Eventos | [`pumpkin-events`](skills/pumpkin-events/SKILL.md) | Manejadores de eventos que modifican, cancelan u observan (chat, entrada de jugadores, rotura de bloques), con el orden en que los manejadores se ejecutan en realidad |
| Planificador | [`pumpkin-scheduler`](skills/pumpkin-scheduler/SKILL.md) | Tareas diferidas y repetitivas que se pueden cancelar, no se inician dos veces y no quedan colgando |
| Almacenamiento | [`pumpkin-data-storage`](skills/pumpkin-data-storage/SKILL.md) | Datos que sobreviven a un reinicio: archivos en la carpeta de datos del plugin, el permiso de archivos y su aprobación, valores guardados en los jugadores |
| Objetos | [`pumpkin-items`](skills/pumpkin-items/SKILL.md) | Crear, entregar, reconocer y retirar objetos: objetos personalizados marcados, conteo y eliminación, un inventario lleno |
| Mundo | [`pumpkin-world-blocks`](skills/pumpkin-world-blocks/SKILL.md) | Leer, colocar y quitar bloques de modo que el servidor y los jugadores coincidan: posiciones, indicadores de actualización, lectura posterior |
| Visualización | [`pumpkin-scoreboard-display`](skills/pumpkin-scoreboard-display/SKILL.md) | Marcador lateral cuyas puntuaciones no se reinician al volver a conectarse ni tras un reinicio, título, barra de acción y una barra de jefe que permanece y llega a quienes se conectan después |
| Jugador | [`pumpkin-player-state`](skills/pumpkin-player-state/SKILL.md) | Teletransporte (una posición guardada conserva su mundo), salud y hambre, modo de juego, experiencia y efectos |
| Efectos | [`pumpkin-particles-sounds`](skills/pumpkin-particles-sounds/SKILL.md) | Sonidos y partículas para un jugador o para todos los que están cerca, detener sonidos y polvo de color, que necesita datos extra construidos a mano |
| Recetas | [`pumpkin-recipes`](skills/pumpkin-recipes/SKILL.md) | Recetas de fabricación con y sin forma, etiquetas como ingredientes, una receta solo para jugadores con permiso y lo que el servidor acepta pero ignora |
| Mobs e IA | [`pumpkin-mobs-ai`](skills/pumpkin-mobs-ai/SKILL.md) | Generar mobs y dirigirlos, una mascota que sigue ahí tras un reinicio y qué objetivos de IA ejecuta de verdad el servidor |
| Mundos | [`pumpkin-worlds`](skills/pumpkin-worlds/SKILL.md) | Un mundo propio del plugin (arena, instancia): abrirlo y descargarlo, borde, reglas de juego y hora, enviar jugadores y devolverlos a donde estaban, también si salieron del servidor estando dentro |
| Hologramas | [`pumpkin-display-entities`](skills/pumpkin-display-entities/SKILL.md) | Texto flotante con un valor en vivo, objetos flotantes que giran y cajas invisibles que reciben clics: se colocan una vez, y tras un reinicio se vuelven a encontrar y se reparan |
| Combate | [`pumpkin-combat`](skills/pumpkin-combat/SKILL.md) | Cancelar y cambiar el daño, PvP que ambos aceptan, el jugador detrás de una flecha, muertes atribuidas al último atacante y lo que un evento de muerte no puede hacer |

Cada skill consta de un `SKILL.md` con una tabla de lo que el servidor hace en realidad, extractos de su plantilla, una lista de comprobación y un registro de lo que se verificó y lo que no. Se instala por separado y no necesita nada fuera de su carpeta.

## Cómo se verifican las skills

```mermaid
flowchart LR
  S["<b>Estática</b><br>el código de la documentación<br>es un extracto de la plantilla"] --> C["<b>Compilación</b><br>compilación release,<br>las advertencias son errores"]
  C --> R["<b>Servidor</b><br>cargado en la<br>versión fijada"]
  R --> J["<b>Jugador Java</b><br>un cliente de pruebas hace clic,<br>escribe y pica bloques"]
  R --> B["<b>Jugador Bedrock</b><br>un cliente sin interfaz se conecta,<br>chatea y ejecuta comandos"]
```

| Capa | Script | Qué comprueba |
|---|---|---|
| Estática | `node scripts/check-skills.mjs` | Que el registro y las carpetas coincidan, el frontmatter, las versiones frente a `targets.json`, que los bloques de código Rust sean extractos de la plantilla y que las skills no hagan referencia a nada fuera de su carpeta |
| Compilación | `node scripts/compile-templates.mjs` | Compilación release de cada plantilla para el objetivo WebAssembly, advertencias como errores, dependencias bloqueadas |
| Ejecución | `node scripts/runtime-check.mjs` | Descarga el servidor fijado (con comprobación de SHA-256), carga los plugins compilados en un servidor de pruebas que solo escucha en loopback y juzga la ejecución a partir de su registro |
| Jugador | `node scripts/client-check.mjs` | Un cliente de pruebas se conecta al servidor de pruebas y juega: clics en menús, comandos en el chat, mensajes de chat, picar un bloque, e informa de lo que tiene y de lo que se le muestra. El cliente necesita Rust nightly. Se ha ejecutado en Windows x64 y Linux x64 |
| Jugador Bedrock | `node scripts/bedrock-check.mjs` | Un cliente Bedrock sin interfaz se conecta al servidor de pruebas, chatea, ejecuta comandos e informa de lo que se le envía (chat, puntuación, títulos, barra de jefe, los objetos de una ventana abierta). No hace clic, no pica ni se mueve. Necesita Node.js 24 y sus propios paquetes npm (`--install`) |
| Evaluación (solo local) | `node scripts/eval-score.mjs` | La misma petición se le da a un agente con y sin las skills, y ambos resultados se califican en un servidor real. Consulta [`eval/`](eval/README.md) |

La comprobación en ejecución no se fía del código de salida: un servidor Pumpkin cuyo plugin no se cargó arranca igualmente y termina con 0. Algunos escenarios son controles negativos, como un `.wasm` roto a propósito, que el verificador debe notificar como fallo.

Los scripts necesitan Node.js 22 o posterior y ningún paquete npm; solo el cliente Bedrock de [`verify/bedrock-client/`](verify/bedrock-client) los usa. Para compilar se necesita rustup con la toolchain stable y el objetivo indicado arriba. La comprobación en ejecución funciona en Linux x64 y Windows x64, las plataformas para las que `targets.json` fija un binario del servidor. En Linux, el servidor fijado necesita glibc 2.43 o posterior (Ubuntu 26.04; en 24.04 no arranca). GitHub Actions ejecuta las capas estática y de compilación con cada cambio ([`skills-compile.yml`](.github/workflows/skills-compile.yml)) y la de servidor cuando cambian las skills, los scripts o `verify/` ([`skills-runtime.yml`](.github/workflows/skills-runtime.yml)). La capa de jugador tiene su propio workflow ([`skills-client.yml`](.github/workflows/skills-client.yml)), que se ejecuta semanalmente, bajo demanda y cuando cambia el cliente de pruebas: un escenario con un jugador falla por sí solo de vez en cuando, así que no bloquea cada cambio. La capa Bedrock tiene igualmente [`skills-bedrock.yml`](.github/workflows/skills-bedrock.yml).

**Lo que no se ejecutó** está escrito al final de cada skill, en una tabla que separa lo «jugado por el cliente de pruebas» de `not run`. Nada de esto se ha observado en un cliente real del juego: las comprobaciones leen lo que envía el servidor, no lo que muestra la pantalla.

## Instalación

Instala directamente desde este repositorio con la [CLI de skills](https://github.com/vercel-labs/skills). Necesita [Node.js](https://nodejs.org) (para `npx`) y no requiere cuenta.

1. En la raíz de tu proyecto de plugin, ejecuta:

   ```bash
   npx skills add MrPippi/Pumpkin-Plugin-Skills
   ```

2. Elige las skills que quieras instalar. La CLI detecta tus herramientas de IA (Claude Code, Codex, Cursor, ...), pregunta para cuáles instalar y si prefieres crear enlaces simbólicos (recomendado) o copiar.
3. Comprueba el resultado con `npx skills list`.

| Objetivo | Comando |
|------|---------|
| Listar las skills disponibles | `npx skills add MrPippi/Pumpkin-Plugin-Skills --list` |
| Instalar una skill | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill pumpkin-project-setup` |
| Instalar todas las skills para herramientas concretas sin preguntas | `npx skills add MrPippi/Pumpkin-Plugin-Skills --skill '*' -a claude-code codex -y` |
| Instalar para todos los proyectos (por ejemplo, en `~/.claude/skills/`) | añade `-g` a cualquier comando `add` |
| Buscar actualizaciones | `npx skills check` |
| Actualizar las skills instaladas | `npx skills update` |
| Eliminar una skill | `npx skills remove pumpkin-project-setup` |

Las skills no se actualizan solas. `npx skills check` compara el commit de Git registrado en `skills-lock.json` con el commit más reciente de este repositorio, no un número de versión, así que cualquier commit nuevo en `main` aparece como una actualización.

<details>
<summary>Instalación manual</summary>

Copia las carpetas de `skills/` en la carpeta desde la que tu herramienta de IA carga las skills:

| Herramienta | Ruta habitual en el proyecto |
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
> Las rutas de las skills varían según la herramienta y la versión; consulta la documentación de la tuya. Muchas herramientas también leen `.agents/skills/` como ubicación compartida.

**¿Tu herramienta no es compatible con Agent Skills?** Indica dónde están las skills desde su archivo de instrucciones (`AGENTS.md`, `.cursorrules`, `.github/copilot-instructions.md`, ...):

```markdown
Before writing Pumpkin plugin code, find the matching skill in <skills-folder>/ by the
description at the top of each SKILL.md, follow that SKILL.md, and start from the Cargo project
in its assets/template/ folder.
```

**¿No usas ninguna herramienta de IA?** Copia `skills/<skill>/assets/template/` y compílalo:

```bash
rustup target add wasm32-wasip3
cargo build --release
```

Peticiones que corresponden a una skill:

```text
"Configura un nuevo plugin de Pumpkin que el servidor cargue de verdad"
"Entrega a los jugadores nuevos un kit inicial una sola vez, también después de un reinicio"
"Muestra las monedas de cada jugador en el marcador lateral y consérvalas tras un reinicio"
```

## Compatibilidad

| Elemento | Compatible |
|------|-----------|
| Servidor Pumpkin | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| Crate de la API de plugins | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Objetivo de compilación | `wasm32-wasip3` |
| Toolchain | Rust 1.97 o posterior (stable) |
| Paper, Spigot, Folia, Bukkit | No cubiertos. Usa [MJP Skills](https://github.com/MrPippi/MJP-Skills), el proyecto hermano para plugins de Paper (Java) |
| Clientes Bedrock | La conexión, el chat, los comandos y los paquetes de pantalla recibidos se ejecutan con un cliente sin interfaz; los clics en menús, los bloques y el movimiento no se ejecutan, y no se probó nada con un cliente Bedrock real |

El servidor rechaza un plugin compilado para otra versión de la API, por eso las skills fijan una sola versión. Las versiones están escritas en un único archivo, [`targets.json`](targets.json); las plantillas, los documentos y la CI deben coincidir con él. ¿Vienes de la API 0.2.x? Consulta las notas de actualización en [`pumpkin-project-setup`](skills/pumpkin-project-setup/SKILL.md).

## Más información

<details>
<summary><b>Cómo usa un agente una skill</b></summary>

1. El agente relaciona tu petición con una skill mediante su descripción y sus palabras clave de activación.
2. Lee el `SKILL.md` de esa skill: cuándo no usarla, las versiones fijadas, una tabla de lo que el servidor hace en realidad con la consecuencia de cada hecho, extractos de la plantilla, una lista de comprobación y el estado de verificación. `examples.md` cubre otras situaciones.
3. Parte del proyecto Cargo de `assets/template/`, que incluye la configuración de compilación que el servidor necesita (el objetivo de compilación, el crate de la API fijado, las dependencias bloqueadas), y lo modifica según lo que pediste.
4. Todo lo que la skill marque como `not run`, `source only` o `unverified` no se probó aquí; tómalo como punto de partida.

</details>

<details>
<summary><b>Estructura del repositorio</b></summary>

```text
Pumpkin-Plugin-Skills/
├── skills/                       # Las skills; la única copia
│   ├── skills-registry.yml       # Índice de las 16 skills
│   └── <skill-id>/
│       ├── SKILL.md
│       ├── examples.md           # Al menos dos situaciones
│       └── assets/template/      # Un proyecto Cargo que compila por sí solo
├── verify/
│   ├── runtime/scenarios.json    # Escenarios de servidor, juzgados a partir del registro del servidor
│   ├── client/                   # Cliente de pruebas y los escenarios que necesitan un jugador
│   ├── bedrock-client/           # Cliente Bedrock sin interfaz y sus escenarios
│   └── fixtures/                 # Plugins de prueba: rotos u obsoletos a propósito, o que prueban llamadas sueltas de la API
├── eval/                         # Evaluación: las mismas tareas con y sin las skills
├── scripts/                      # Comprobación estática, compilación de plantillas, comprobación en ejecución, comprobación con jugador, evaluación, comprobación previa a la publicación
├── targets.json                  # El único lugar donde se escriben las versiones
├── CHANGELOG.md
└── CLAUDE.md                     # Reglas de mantenimiento para agentes de IA que trabajan en este repositorio (chino tradicional)
```

</details>

<details>
<summary><b>Contribuir</b></summary>

Las contribuciones son bienvenidas. Para añadir una skill:

1. Crea `skills/<id>/` con un proyecto Cargo en `assets/template/` (copia una plantilla existente y cambia `[package] name`). No pertenece a ningún workspace ni tiene dependencias `path`; incluye su `Cargo.lock` en el commit.
2. Escribe `SKILL.md` y `examples.md` (al menos dos situaciones). Procura que `SKILL.md` tenga menos de 300 líneas. Cada bloque de código `rust` debe ser un extracto contiguo de un archivo de la plantilla; los ejemplos erróneos se marcan con `rust,bad`.
3. Añade la entrada a [`skills/skills-registry.yml`](skills/skills-registry.yml).
4. Añade al menos un escenario a `verify/runtime/scenarios.json`, y otro a `verify/client/scenarios.json` cuando el comportamiento necesite un jugador. Un plugin que deba fallar va en `verify/fixtures/<name>/`, nunca en una skill.
5. Ejecuta las comprobaciones:

   ```bash
   node --test "scripts/tests/*.test.mjs"   # unit tests of the scripts
   node scripts/check-skills.mjs            # static, needs no Rust
   node scripts/compile-templates.mjs       # needs rustup stable and the target above
   node scripts/runtime-check.mjs           # Linux x64 or Windows x64
   node scripts/client-check.mjs --build    # player scenarios; builds the test client (nightly Rust)
   node scripts/bedrock-check.mjs --install  # Bedrock player scenarios; Node.js 24
   ```

6. Añade la fila a la tabla de skills de cada README, actualiza el número de skills y de escenarios y describe el cambio en `CHANGELOG.md`.

Los datos sobre la API proceden del código fuente del crate `pumpkin-plugin-api` fijado o de una ejecución, nunca de la memoria. A una comprobación que falla se le busca la causa, no se relaja la comprobación. Las reglas completas están en [`CLAUDE.md`](CLAUDE.md).

</details>

[Evaluación](eval/RESULTS.md) · [Registro de cambios](CHANGELOG.md) · [Reglas de mantenimiento](CLAUDE.md)

## Licencia

[MIT](LICENSE) © MrPippi. Las plantillas dependen únicamente de `pumpkin-plugin-api` (MIT OR Apache-2.0) y no contienen código del servidor Pumpkin, que es GPL-3.0.

No es un producto oficial de Minecraft. No está aprobado por Mojang ni Microsoft, ni asociado con ellos, y no está afiliado al proyecto Pumpkin.
