# Pumpkin Commands: Examples

## Example 1: Add a subcommand with a number argument

Request: "Add `/points take <targets> <amount>` for operators."

1. Add the branch in `build` in `src/tree.rs`. It has the same shape as `add` without the optional
   reason: a literal, then the two arguments, the handler on the last one.

```rust
    let amount = CommandNode::argument(AMOUNT, &ArgumentType::Integer((Some(MIN_AMOUNT), Some(MAX_AMOUNT))))
        .execute(Add)
        .then(CommandNode::argument(REASON, &ArgumentType::String(StringType::Greedy)).execute(Add));
    let add = CommandNode::literal("add").then(CommandNode::argument(TARGETS, &ArgumentType::Players).then(amount));
```

   For `take`, leave out the `.then(... REASON ...)` line, use a new handler struct, and add
   `.then(take)` to the `Command` at the end of `build`.

2. Write the handler by copying `Add`: the permission check comes first, then each argument is
   matched against the variant its type produces.

```rust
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
```

3. The limits `1..=100` come from the argument type. Do not repeat them in the handler: the parser
   already answered `Integer must not be less than 1: found 0` and never called it.

## Example 2: "My argument is always empty"

Symptom: the handler runs, but the text it reads is `""`.

```rust,bad
// The node was registered as "player", the handler asks for "target":
let Arg::Simple(name) = args.get_value("target") else { return Ok(0) };
// name == "" - a name that is not in the tree does not fail, it reads as an empty string
```

Fix: one constant per argument, used in both places.

```rust
pub const TARGETS: &str = "targets";
pub const AMOUNT: &str = "amount";
pub const REASON: &str = "reason";
pub const NAME: &str = "name";
```

The same empty value is what an optional argument gives when it was not typed, which is how the
template tells "no reason" apart:

```rust
        let reason = match args.get_value(REASON) {
            Arg::Simple(text) if !text.is_empty() => text,
            _ => "no reason given".to_string(),
        };
```

## Example 3: "The plugin stopped loading after I added a permission"

Server log:

```text
Failed to initialize plugin my-commands: Permission points.manage must use the plugin's namespace (my-commands)
```

A node must begin with the plugin name and a colon. Derive it from the package name so that renaming
the crate cannot break it:

```rust
const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":points");
pub const MANAGE: &str = concat!(env!("CARGO_PKG_NAME"), ":points.manage");
```

## Example 4: Players see "Could not parse command: ..." for my own error

That prefix is added by the server to every `Err` a handler returns. Two ways to live with it:

- Keep returning `Err(CommandError::CommandFailed(...))` with a text that reads well after the prefix
  (`Could not parse command: No such player.`). The command then counts as failed.
- Send the message yourself and return `Ok(0)`: no prefix, but the command counts as succeeded with
  result 0.

```rust
fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}
```
