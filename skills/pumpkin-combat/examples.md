# Pumpkin Combat: Examples

## Example 1: "I cancel the death, but the player dies anyway and loses everything"

```rust,bad
impl EventHandler<PlayerDeathEvent> for SecondLife {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerDeathEvent>) {
        let _ = event.update(|death| death.cancelled = true);
    }
}
```

Cause: when this event comes, health is 0 already. Cancelling only skips the message and the
dropping of the items, and the items are then cleared at the respawn.

Fix: catch it one step earlier, in `EntityDamageEvent`, where the damage can be lowered to what the
player survives. `Falls` in the template does this for falls; without the check of `damage_type` it
does it for every kind of damage. Then heal the player or send them home.

For "keep the inventory", set the game rule `KeepInventory` of the world. `keep_inventory` of the
event is ignored.

## Example 2: "My PvP protection stops swords but not bows"

```rust,bad
let Some(damager) = hit.target_world.get_entity_by_id(hit.damager_id) else { return };
let Some(attacker) = server.get_player_by_uuid(damager.get_uuid()) else { return };
```

Cause: for a bow the damager is the arrow, which is no player, so the handler returns early and
the hit goes through.

Fix: `attacker` in the template, which looks at `shooter_uuid` first.

## Example 3: "The damage counter shows ten times too much"

Cause: the events come before the server drops hits that arrive too soon after the last one. Fire,
lava and cactus send them many times a second.

Fix: compare health. Read `get_health()` in the event, look again one tick later with
`scheduler::schedule_delayed_task(1, ...)`, and count the difference. This also takes armour into
account. Healing in the same tick makes the difference smaller.

## Example 4: Rewards for kills

Request: "Give 10 coins per kill, but not for killing the same friend over and over."

- Pay in `Deaths`, next to where the kill is counted: it runs once per death.
- The template's record has only the last hit. For the rule about friends keep a second map from
  killer and victim to an `Instant`, and pay again only after, say, ten minutes.
- `EntityDeathEvent` comes for players too. A plugin that pays for mobs there has to leave out
  players, or a kill is paid twice.
