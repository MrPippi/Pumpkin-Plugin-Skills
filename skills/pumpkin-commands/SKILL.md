---
name: pumpkin-commands
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡註冊指令：子指令、別名、有型別與範圍的參數、選填參數、自動補全、每個子指令各自的權限，以及正確讀取參數。Use when a Pumpkin plugin needs a command with subcommands, aliases, typed or optional arguments, tab completion or per-subcommand permissions, when an argument reads as empty, when a command fails with 'Could not parse command', or when the plugin does not load after adding a permission. Uses Command, CommandNode, ConsumedArgs and CommandHandler of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit or Brigadier in Java."
---

# Pumpkin Commands

## Purpose

Register a command tree and read its arguments without the mistakes the type signatures do not show:
an argument that silently reads as an empty string, a permission node that stops the plugin from
loading, a subcommand anyone can run, and an error message that reaches the player with a misleading
prefix. The project in `assets/template/` is a `/points` command with two subcommands. It is compiled,
loaded into the pinned server release, and run from the console and by a test client, with and without
operator rights.

## Triggers

- 註冊指令、子指令、指令別名 / register a command, subcommand, command alias
- 指令參數、數字範圍、選填參數、玩家選擇器 / command arguments, number range, optional argument, player selector
- 指令補全、Tab 補全 / command suggestions, tab completion
- 指令權限、只有 OP 能用 / command permission, operators only
- 參數讀到空字串、`Could not parse command` / argument reads as empty, `Could not parse command`
- `Command`, `CommandNode`, `ConsumedArgs`, `CommandHandler`, `register_command`, `ArgumentType`

## When not to use

- A new project that does not build or load yet: set the project up first (the minimal project needs
  `crate-type = ["cdylib"]`, the `wasm32-wasip3` target and `register_plugin!`).
- A menu opened by a command: the command part is one line; the menu is the work.
- Paper, Spigot, Bukkit or Brigadier in Java: none of this API exists there.

## Versions

| Item | Value |
|---|---|
| Server | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer, stable channel |

## Inputs

| Input | Required | Notes |
|---|---|---|
| Command tree | yes | Name, aliases, subcommands, the type of every argument |
| Permissions | no | Who may run which subcommand; default is everyone |

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| A permission node must start with `<plugin name>:` | Otherwise loading fails with `Permission ... must use the plugin's namespace`. Build nodes from `CARGO_PKG_NAME` | run |
| `register_command(command, node)` takes one node for the whole command | A subcommand that needs more checks it in its handler with `sender.has_permission` | run |
| `CommandNode::require` is not implemented by the server | Calling it fails. Do not use it for per-subcommand permissions | source only |
| `args.get_value(name)` of an argument that was not typed returns `Arg::Simple("")` | There is no `Option`. Match the expected variant and treat anything else as absent | run |
| Every string argument arrives as `Arg::Simple`, also `StringType::Greedy` | Do not expect `Arg::Msg` for a greedy string | run (single word, greedy), source only (quotable) |
| An integer argument arrives as `Arg::Num(Ok(Number::Int32(n)))` | `Number` is not re-exported from `command`; import it from `command_wit` | run |
| Bounds given to `ArgumentType::Integer` are enforced before the handler runs | The player sees `Integer must not be more than 100: found 101`; the handler is not called | run |
| A name that matches no online player still reaches the handler | Handle "not `Arg::Players`" and an empty list | run (unknown name) |
| `Err(CommandError::CommandFailed(text))` is shown as `Could not parse command: <text>` | Write the text so that it reads well after that prefix, or send your own message and return `Ok(0)` | run |
| `Err(CommandError::PermissionDenied)` is shown as `Could not parse command: Permission denied` | Same prefix | run |
| A handler is called for the console too | `sender.as_player()` is `None` there; say what the console must add | run |
| Only some argument types are implemented | See the list below; the others fail at registration with `Unimplemented argument type` | source only |
| A plugin that registered a command is not fully unloaded | The server logs `registered commands, keeping its library loaded`; the commands stay until restart | run |

Implemented argument types (server source): `Bool`, `Float`, `Double`, `Integer`, `Long`, `String`,
`Entities`, `Entity`, `Players`, `GameProfile`, `BlockPos`, `Position3d`, `Position2d`, `BlockState`,
`BlockPredicate`, `Item`, `ItemPredicate`, `Component`, `Rotation`, `ResourceLocation`, `Resource`,
`EntityAnchor`, `Gamemode`, `Difficulty`, `Time`. Only `Players`, `Integer` and `String` were run here.

## The tree

`then`, `execute` and `suggest` consume the node and return it, so each branch is one expression.
An optional argument is a node that has a handler and also a child with a handler: both
`/points add Alex 5` and `/points add Alex 5 well done` reach `Add`.

```rust
pub fn build() -> Command {
    // `then` and `execute` consume the node and return it, so a branch is one expression.
    // An optional argument is a node that executes and also has a child that executes.
    let amount = CommandNode::argument(AMOUNT, &ArgumentType::Integer((Some(MIN_AMOUNT), Some(MAX_AMOUNT))))
        .execute(Add)
        .then(CommandNode::argument(REASON, &ArgumentType::String(StringType::Greedy)).execute(Add));
    let add = CommandNode::literal("add").then(CommandNode::argument(TARGETS, &ArgumentType::Players).then(amount));

    let name = CommandNode::argument(NAME, &ArgumentType::String(StringType::SingleWord))
        .suggest(NameSuggestions)
        .execute(Show);
    let show = CommandNode::literal("show").execute(Show).then(name);

    // The first name is the command, the others are aliases.
    Command::new(&["points".to_string(), "pts".to_string()], "Show and give points")
        .then(add)
        .then(show)
}
```

Argument names are the keys the handler reads, so keep them as constants next to the tree:

```rust
pub const TARGETS: &str = "targets";
pub const AMOUNT: &str = "amount";
pub const REASON: &str = "reason";
pub const NAME: &str = "name";

pub const MIN_AMOUNT: i32 = 1;
pub const MAX_AMOUNT: i32 = 100;
```

## Registration

Register the permission nodes first, then the command with the node that guards all of it.

```rust
// A permission node must start with the plugin name and a colon, or the plugin fails to load.
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":points");
pub const MANAGE: &str = concat!(env!("CARGO_PKG_NAME"), ":points.manage");
```

```rust
        // Register the nodes before the command that uses them.
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /points".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        context.register_permission(&Permission {
            node: MANAGE.to_string(),
            description: "Give points with /points add".to_string(),
            default: PermissionDefault::Op(PermissionLevel::Two),
            children: Vec::new(),
        })?;

        // One permission guards the whole command; subcommands check their own in the handler.
        context.register_command(tree::build(), USE.to_string()).await;
```

`PermissionDefault::Allow` lets everyone in, `Op(PermissionLevel::Two)` only operators of that level.
`register_command` is async and takes the node as a `String`.

## Reading arguments

```rust
impl CommandHandler for Add {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        // The command's permission let the sender in; this subcommand needs a stronger one.
        if !sender.has_permission(MANAGE.to_string()).await {
            return Err(CommandError::PermissionDenied);
        }
        // Match the variant: an argument that is not there reads as `Arg::Simple("")`.
        let Arg::Players(targets) = args.get_value(TARGETS) else {
            return Err(failed("No such player."));
        };
        let Arg::Num(Ok(Number::Int32(amount))) = args.get_value(AMOUNT) else {
            return Err(failed("The amount is not a whole number in range."));
        };
        let reason = match args.get_value(REASON) {
            Arg::Simple(text) if !text.is_empty() => text,
            _ => "no reason given".to_string(),
        };
```

The value returned with `Ok` is the command's result number, not a message. Messages go through
`sender.send_message` (works for players and the console).

A handler that works for the console and for players, with an argument that may be missing:

```rust
impl CommandHandler for Show {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let name = match args.get_value(NAME) {
            Arg::Simple(name) if !name.is_empty() => name,
            // No name: a player asks about themselves, the console has to say whom it means.
            _ => match sender.as_player() {
                Some(player) => player.get_name(),
                None => return Err(failed("Say whose points: /points show <name>")),
            },
        };
```

## Suggestions

```rust
impl CommandSuggestionHandler for NameSuggestions {
    async fn suggest(&self, _sender: CommandSender, _server: Server, request: SuggestionRequest) -> CommandSuggestions {
        let typed = request.remaining.to_lowercase();
        let values = table()
            .keys()
            .filter(|name| name.to_lowercase().starts_with(&typed))
            .map(|name| CommandSuggestion { value: name.clone(), tooltip: None })
            .collect();
        // `start` and `length` say which part of the input the suggestions replace.
        CommandSuggestions { start: request.start, length: u32::try_from(request.remaining.len()).unwrap_or(0), values }
    }
}
```

Attach the handler with `.suggest(...)` on the argument node. `request.remaining` is what was typed
for this argument so far; `start` and `length` tell the client which part to replace.

## State

Handlers are unit structs, so shared data lives in a `static`. Lock, copy what is needed, unlock:
a guard held across `.await` blocks every other handler.

```rust
static POINTS: Mutex<BTreeMap<String, i64>> = Mutex::new(BTreeMap::new());

// Never held across an `.await`.
fn table() -> MutexGuard<'static, BTreeMap<String, i64>> {
    POINTS.lock().unwrap_or_else(PoisonError::into_inner)
}
```

Everything in it is lost when the server stops. Saving is a separate concern.

## Checklist

1. Permission nodes start with the package name and are registered before the command.
2. Every argument name appears once as a constant, used by both the tree and the handlers.
3. Every `get_value` is matched against the variant its argument type produces; the fallback arm
   handles "not typed".
4. Subcommands with their own permission check it first in the handler.
5. Number limits are in the argument type, not re-checked by hand.
6. Handlers that need a player handle `as_player() == None` with a message for the console.
7. Error texts read well after `Could not parse command: `.
8. `cargo build --release`, copy the `.wasm` from `target/wasm32-wasip3/release/` into `plugins/`,
   and try each branch as console, as a normal player and as an operator.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads | compiled and run on the server |
| `show` with and without a name, alias `pts`, console without a name is refused | run from the console |
| Too many arguments are refused by the parser | run from the console and by the test client |
| `add` as operator: required and optional arguments, `@a`, totals add up | run by the test client |
| Amounts outside 1..=100 are refused before the handler | run by the test client |
| `add` without operator rights is denied, `show` still works | run by the test client |
| Suggestions shown while typing | not run: the handler compiles and is registered, the test client does not request completions |
| `Quotable` strings, the other argument types | not run |
| `CommandNode::require` | not run: the server source returns `not implemented` |
| Command blocks and RCON as senders | not run |
| Bedrock: `add` without operator rights is refused, with them it adds; `show` answers. A refused or failed command arrives as the key `commands.generic.syntax` with the message as its parameter | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
