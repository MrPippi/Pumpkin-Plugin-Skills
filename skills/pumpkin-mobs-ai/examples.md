# Pumpkin Mobs and AI: Examples

## Example 1: "My custom AI goal never runs"

```rust,bad
// Compiles, returns an id, and none of Patrol's methods is ever called.
let id = register_ai_goal(Patrol);
mob.add_custom_ai_goal(1, id);
```

Nothing is wrong with the goal: this server release does not run goals of plugins. Move the
decision into a repeating task and tell the mob where to go:

```rust
/// The repeating task.
pub async fn tick(server: Server) {
    for player in server.get_all_players() {
        let mut pets = pet::near(&player).await.into_iter();
        if let Some(pet) = pets.next() {
            steer(&player, &pet).await;
        }
        // Left behind somewhere and replaced since: one pet for each player.
        for spare in pets {
            spare.as_entity().remove();
        }
    }
}
```

What was in `can_start` becomes the `if` at the top of the steering function, what was in `tick`
becomes its body, and `stop` becomes `stop_navigation`.

## Example 2: "Guards that attack whoever enters the vault"

- Spawn an iron golem or a husk, give it a name (a husk without one despawns), mark it with
  `set_string`, and call `set_invulnerable(true)` if it must not die.
- `clear_ai_goals`, `stop_navigation`, then `add_ai_goal(1, BuiltinAiGoal::MeleeAttack(1.0))`.
  `ZombieAttack` is ignored.
- In the repeating task look for players in the box of the vault (`get_entities_in_box`), and call
  `set_target(Some(player.as_entity()))`. When nobody is there: `set_target(None)` and
  `navigate_to_pos` back to the post.
- Do all of that again after a restart: the goals are gone, the mark is not.

## Example 3: "Right-clicking the NPC opens the shop twice"

The player's client sends the click once for each hand, and `PlayerInteractEntityEvent` does not say
which. Opening a menu, paying or toggling in the handler happens twice. Do something that may be
repeated:

```rust
        let answer = if owner == click.player.get_id().to_string() {
            if let Some(pet) = entity.as_mob() {
                pet.set_ai_disabled(true);
            }
            "Your pet waits here. /pet calls it."
        } else {
            "This is not your pet."
        };
```

What must happen once, such as opening a menu, belongs in a handler of
`PlayerInteractAtEntityEvent` that acts only when `hand` is 0. That event does not come when
`PlayerInteractEntityEvent` was cancelled, so cancel it instead, for both hands: otherwise what the
mob normally does on a click happens as well (source only). The server sends it for Java players
only (source only); a click of a Bedrock player is just a `PlayerInteractEntityEvent`.

## Example 4: "The pet runs away after every restart"

Goals are not saved, so a pig is a normal pig again. The template notices it by the runtime id,
which is new each time the mob is loaded:

```rust
    let id = pet.as_entity().get_id();
    let known = {
        let mut prepared = PREPARED.lock().unwrap_or_else(PoisonError::into_inner);
        prepared.get_or_insert_with(HashMap::new).insert(owner.to_string(), id)
    };
    if known == Some(id) {
        return;
    }
```

A list of prepared UUIDs would be wrong here: the UUID stays the same when a chunk is unloaded and
loaded while the server runs, and the goals are gone all the same.
