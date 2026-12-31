---
name: pumpkin-combat
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡處理戰鬥：取消或改變傷害、控制玩家對戰（PvP）、辨認近戰與箭矢背後是哪位玩家、計算擊殺、改死亡訊息、判斷玩家是否正在戰鬥。Use when a Pumpkin plugin must cancel or multiply damage, switch PvP per player or area, find who shot an arrow or who killed a player, count kills, change death messages, or when a cancelled death still kills, keep_inventory of the event does nothing, or damage events arrive far more often than the player is hurt. Uses EntityDamageEvent, EntityDamageByEntityEvent and PlayerDeathEvent of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (EntityDamageByEntityEvent#getDamager) and not for mob behaviour."
---

# Pumpkin Combat

## Purpose

Decide who can hurt whom, how much, and who gets the kill. The events look like those of other
servers and behave differently in the places that matter: a death cannot be cancelled, the event
names no killer, the shooter of an arrow is a separate field, and the damage in the event is not
what the player loses. The project in `assets/template/` has PvP that both sides have to agree to,
extra damage against mobs, falls that do not kill, and kills credited to the last attacker. It is
compiled, loaded into the pinned server release and played by two test clients that hit each other.

## Triggers

- 取消傷害、傷害倍率、減傷 / cancel damage, damage multiplier
- PvP 開關、安全區、新手保護 / PvP toggle, safe zone, protection for newcomers
- 誰射的箭、誰殺的 / who shot the arrow, who killed the player
- 擊殺數、死亡訊息、戰鬥標記 / kill counter, death message, combat tag
- `EntityDamageEvent`, `EntityDamageByEntityEvent`, `PlayerDeathEvent`, `EntityKnockbackEvent`

## When not to use

- Making a mob attack or stop: that is mob behaviour.
- Damaging or healing a player from a command: that is player state.
- PvP off for the whole server with nothing else: `enabled = false` under `[pvp]` in `pumpkin.toml`
  does it, but it also stops every hit by hand on mobs (run). With a plugin mobs can still be hit.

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
| Rule | yes | Which damage, between whom, cancelled or changed to what |
| Kill | no | What a kill is worth, and whether pushing somebody off a cliff is one |

## The order of a hit

`EntityDamageEvent`, then `EntityDamageByEntityEvent` when an entity did it or
`EntityDamageByBlockEvent` for cactus, campfire and the like, then `EntityKnockbackEvent`. On a
death `EntityDeathEvent` and, for a player, `PlayerDeathEvent` follow (run). Each step sees the
damage the step before left, and a cancelled `EntityDamageEvent` ends it: the later ones do not come.

## What the events tell

| Fact | Consequence | Checked |
|---|---|---|
| `entity_id` and `damager_id` are `i32`, `Entity::get_id()` is `u32`. An `Entity` has no way to become a `Player` | `world.get_entity_by_id(id)`, then `server.get_player_by_uuid(entity.get_uuid())` | run |
| For an arrow or snowball `damager_id` is the projectile. The shooter is in `shooter_uuid`, which is `None` for a hit by hand | Look at `shooter_uuid` first, see `attacker` below | run (arrow of a skeleton, snowball of a player) |
| **The events come before armour, shield and the half second after a hit in which nothing hurts.** Next to a cactus they came in every tick, and health went down about once in ten | Do not add up `damage` as "damage dealt", and do not play a sound or give a reward per event | run (cactus); armour and shield are from the source |
| A snowball arrives as damage 0 | It still counts as a hit | run |
| A player who strikes again before the weapon is ready does less damage, and the event has the lower value | Multiply the value, do not replace it | run (3.1 in place of 4) |

## What can be changed

| Change | Effect | Checked |
|---|---|---|
| `cancelled = true` in a damage event | No damage and no push | run |
| `damage *= 2.0` | Twice the health lost, without armour | run |
| `damage = 0.0`, or below 0 | No health lost, but the push still happens. Below 0 does not heal | run |
| `cancelled = true` in `EntityKnockbackEvent` | Damage without the push | event cancelled: run; the missing push was not measured |
| `death_message` of `PlayerDeathEvent` | Shown to everyone | run |
| **`cancelled = true` in `PlayerDeathEvent`** | **The player dies all the same**, without a message, and the inventory is gone: not dropped, not kept | run |
| `keep_inventory = true` in `PlayerDeathEvent` | Ignored: the items drop. The game rule `KeepInventory` works | run |

To keep somebody alive, act on the damage, before the death. All handlers that change something
have to be registered with `true` (blocking).

## Finding the attacker

```rust
/// The player with this entity id. An entity handle does not turn into a player by itself.
fn player(server: &Server, world: &World, id: i32) -> Option<Player> {
    server.get_player_by_uuid(world.get_entity_by_id(id)?.get_uuid())
}

/// The player behind a hit. For an arrow or a snowball the damager is the projectile, and the
/// shooter comes apart from it.
fn attacker(server: &Server, hit: &EntityDamageByEntityEvent) -> Option<Player> {
    match hit.shooter_uuid {
        Some(shooter) => server.get_player_by_uuid(shooter),
        None => player(server, &hit.target_world, hit.damager_id),
    }
}
```

This does not cover a player's wolf, or lava that a player poured.

## Cancelling and changing hits

```rust
        let Some(attacker) = attacker(&server, &hit) else { return };
        let result = match player(&server, &hit.target_world, hit.entity_id) {
            // Multiplied, not set: another plugin may have changed the damage before.
            None => event.update(|hit| hit.damage *= AGAINST_MOBS),
            // Your own arrow can come down on you.
            Some(victim) if victim.get_id().to_string() == attacker.get_id().to_string() => return,
            Some(victim) if pvp::agreed(&attacker).await && pvp::agreed(&victim).await => {
                credit::note(&attacker, &victim);
                return;
            }
            Some(_) => {
                attacker.show_actionbar(TextComponent::text("You two are not in a fight."));
                event.update(|hit| hit.cancelled = true)
            }
        };
```

A cancelled event still reaches later handlers, so the handler looks at `hit.cancelled` first.
For a safe zone, replace `agreed` with a check of `victim.get_position()` and the world, and check
the attacker's position too, or people shoot out of the zone.

## Who gets the kill

`PlayerDeathEvent` names the dead player and nobody else. A player who is hit and then falls dies
of the fall. Remember the last hit and ask for it at the death:

```rust
/// The name of the player who hit this one last, if that was a moment ago.
fn opponent(player: &Player) -> Option<String> {
    let hits = last_hits();
    let hit = hits.as_ref()?.get(&player.get_name())?;
    (hit.at.elapsed() < MEMORY).then(|| hit.by.clone())
}
```

```rust
        // The killer may have left the server since.
        if let Some(killer) = server.get_player_by_name(&killer) {
            let kills = killer.get_int(NAMESPACE, KILLS).await.unwrap_or(0) + 1;
            killer.set_int(NAMESPACE, KILLS, kills).await;
        }
```

The same record answers "is this player in a fight?". The template uses it to refuse `/pvp off`;
use it for `/home`, `/spawn` and leaving an arena as well.

## Keeping a player alive

```rust
        // This runs before armour takes its part off, so the player may keep a little more.
        let most = (player.get_health() - LEFT_BY_A_FALL).max(0.0);
        if hit.damage > most && event.update(|hit| hit.damage = most).is_err() {
            tracing::error!("the handler must be registered as blocking");
        }
```

## Checklist

1. The attacker is looked up through `shooter_uuid` first.
2. Handlers that change or cancel are registered as blocking.
3. Damage is multiplied, not overwritten.
4. A hit is cancelled, not set to 0, when nothing at all should happen.
5. Deaths are prevented in the damage event; `PlayerDeathEvent` changes only the message.
6. Nothing is counted or paid per damage event.
7. The kill is credited from a record of the last hit, with a time limit.
8. Tested with two players: by hand, with a projectile, and with a fall after a hit.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads | compiled and run on the server |
| No PvP unless both agree, by hand and with a snowball; hits land when both do | played by two test clients |
| `/pvp off` is refused right after a hit and works later | played by two test clients |
| A kill changes the message and the count, and the count is there after a restart | played by two test clients |
| A fall after a hit is credited; a fall alone leaves 1 health | played by the test clients |
| 1.5 times the damage to a cow | played by the test client |
| Order and content of the events, what each change does, the two traps of `PlayerDeathEvent` | played by the test clients with separate test code |
| Armour, shields, potions, explosions, tamed animals, critical hits | not run |
| Bedrock: the commands answer | played by the Bedrock test client; fighting is not run |
