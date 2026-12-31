---
name: pumpkin-mobs-ai
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡生成生物並控制牠的行為：跟隨、等待、導航、鎖定目標、右鍵互動，並讓牠在重啟後還認得。Use when a Pumpkin plugin spawns a mob, pet, guard or NPC, makes it follow, walk, wait or attack, when a custom AiGoal never runs, when a built-in goal does nothing, when a mob despawns or goes back to its normal behaviour after a restart, or when one right click counts twice. Covers spawn_entity, the Mob, LivingEntity and Entity handles, BuiltinAiGoal, navigate_to_entity, data on mobs, and entity events of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (Citizens, PathfinderGoal, Mob.getPathfinder) and not for new mob types or models."
---

# Pumpkin Mobs and AI

## Purpose

Spawn a mob, decide what it does, and still know it after a restart. The obvious way is closed:
`AiGoal`, the trait for behaviour of your own, is accepted by the server and then never runs. What
works is a repeating task that steers the mob with the navigation calls. The project in
`assets/template/` is a pet that follows its owner, waits when it is clicked, cannot be hurt, and is
found again after a restart. It is compiled, loaded into the pinned server release, and played by a
test client that walks away, clicks, hits, leaves and comes back.

## Triggers

- 生成生物、召喚怪物、NPC / spawn a mob, summon, NPC
- 寵物、跟隨玩家、守衛 / pet, follow the player, guard
- 生物 AI、尋路、導航、鎖定目標 / mob AI, pathfinding, navigation, target
- 自訂 goal 沒有執行、內建 goal 沒反應 / `AiGoal` never runs, built-in goal does nothing
- 生物消失、重啟後亂走 / mob despawned, wanders off after a restart
- 右鍵點生物觸發兩次 / right click on a mob counts twice
- `spawn_entity`, `add_custom_ai_goal`, `BuiltinAiGoal`, `navigate_to_pos`, `PlayerInteractEntityEvent`

## When not to use

- Blocks, chunks and worlds: that is world handling. Health, effects and teleporting of *players*: player state.
- A new kind of mob or a new model: a plugin can only use the mobs of the game.
- Paper, Spigot or Bukkit: `PathfinderGoal`, `Mob.getPathfinder()` and Citizens do not exist here.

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
| Mob | yes | Which one, where it appears, and whom it belongs to |
| Behaviour | yes | What it does, what ends it, and whether it has to survive a restart |

## Behaviour: what runs and what does not

| Call | On this release | Checked |
|---|---|---|
| `register_ai_goal` and `add_custom_ai_goal` | Return normally. **None of the goal's callbacks is ever called**, not even `can_start` | run (cow and husk, 100 ticks), and the server source answers "no" for every such goal |
| `BuiltinAiGoal::MeleeAttack` | Works together with `set_target`, on a cow too: it hurts the player | run |
| `BuiltinAiGoal::Swim`, `LookAtPlayer`, `WanderAround`, `LookAround`, `EscapeDanger` | Implemented | source only |
| `BuiltinAiGoal::ZombieAttack`, `AvoidEntity` | **Accepted and ignored.** Use `MeleeAttack` in place of `ZombieAttack` | run |
| `BuiltinAiGoal::BlazeAttack`, `CreeperIgnite`, `EatGrass` | Accepted and ignored | source only |
| `navigate_to_pos`, `navigate_to_entity` | Walk there once. They return `true` even for a place that cannot be reached, and a moving target is not followed: call again every second or so | run |
| `has_reached_destination` | `true` whenever the mob is not walking, also when it gave up. Compare positions instead; it stops a little over a block short | run |
| `can_reach(pos, distance)` | Tells whether there is a way | run |
| `clear_ai_goals` | Takes the mob's own behaviour away but not a walk that has begun: call `stop_navigation` as well | run |
| `set_ai_disabled(true)` | The mob stands still and `navigate_to_*` has no effect until it is `false` again. Kept across a restart | run |
| `set_target` | Alone it moves nothing: a goal has to act on it | run |

## The life of a mob

| Fact | Consequence | Checked |
|---|---|---|
| `spawn_entity` always returns a handle, and `is_valid()` is `true`, also when another plugin cancelled the spawn or the chunk is not loaded | Ask `world.get_entity_by_uuid(entity.get_uuid())`: `None` means there is no mob | run |
| A hostile mob more than 128 blocks from every player is removed; **with a custom name it stays** | Name every mob that has to last | run (a husk 140 blocks away: gone; with a name: still there). The 128 is from the source |
| Custom name, health, maximum health, `set_ai_disabled`, `set_invulnerable`, custom data and scoreboard tags are saved with the mob | Store on the mob what belongs to it (`PersistentDataHolder`) | run (restart) |
| **Goals are not saved.** After a restart the mob has the normal behaviour of its kind back | Clear them again, see `prepare` below | run |
| `get_id()` changes when the mob is loaded again, `get_uuid()` does not | Keep the UUID, or no list at all. Entity handles are for the moment | run |
| A mob in a chunk that is not loaded is in none of the lists, and `get_entity_by_uuid` returns `None` | "Not found" does not mean dead | run |
| **When the server starts again, mobs can sink into the floor they stood on**, before its blocks hold them. Seen in 3 of 36 runs with several servers on four cores. In each of the three, 12 to 15 animals of the world died in the same seconds; the player was unharmed by it. It was never seen with a disabled AI | Disable the AI when nobody uses the mob, as the template does when the owner leaves. A mob that has to stay awake: store its place on it and teleport it back | run; the cause in the server is not known |
| `remove()` deletes without drops or a death; `damage()` with a large amount kills, with drops | | run |

## Seen by players

| Fact | Checked |
|---|---|
| Name, glowing, `Sheep` sheared, `Creeper` powered, `Slime` size and `Zombie` baby are shown at once | run |
| `Ageable::set_baby` and the profession and level of a `Villager` change on the server only. Every player is shown the old look, also one who joins afterwards, until the mob is loaded again, for example by a server restart. For a small mob at once, use a `Zombie` | run |

## Events

| Event | Fact | Checked |
|---|---|---|
| `PlayerInteractEntityEvent` | **One right click arrives as two equal events, one for each hand**, unless the client finds a use for the first: a villager gets one, a pig without a saddle two. A hit is one (`action` is `Attack`). Set a state, do not toggle, and cancel both | run, with a client that imitates the vanilla one; when that one sends two was read from its code (26.4.1) |
| `PlayerInteractAtEntityEvent` | Follows each right click that was not cancelled, and knows the `hand`: 0 is the main hand, 1 the other. Act on 0 only to act once. Not sent for Bedrock players | run; Bedrock: source only |
| `EntitySpawnEvent` | Can be cancelled. `entity_type` is a number as text (`"30"` for a cow), not a name: look the mob up by `entity_id` if it is needed | run |
| `EntityDamageEvent` | Can be cancelled; also arrives for `damage()` of a plugin and for players | run |
| `EntityDeathEvent` | `dropped_exp` is 0 even when experience drops | run |
| `EntityRemoveEvent` | Never arrives, neither for `remove()` nor for a death | run |

Handlers that cancel must be registered with `true` (blocking).

## Steering instead of a goal

```rust
async fn steer(player: &Player, pet: &Mob) {
    // Told to wait
    if pet.is_ai_disabled() {
        return;
    }
    prepare(&player.get_id().to_string(), pet).await;

    let entity = pet.as_entity();
    let (from, to) = (entity.get_position(), player.get_position());
    let distance = (from.0 - to.0).hypot(from.1 - to.1).hypot(from.2 - to.2);
    if distance > TELEPORT && player.as_entity().is_on_ground() {
        entity.teleport(to, player.get_world()).await;
    } else if distance > NEAR {
        // Walks to where the player is now and does not keep following: call it again and again.
        pet.navigate_to_entity(player.as_entity(), SPEED);
    } else {
        pet.stop_navigation();
    }
}
```

`prepare` replaces the mob's own behaviour once for each time the mob is loaded:

```rust
/// Takes the pig's own behaviour away. The server gives it back whenever the mob is loaded again,
/// and the mob then has a new runtime id: that is how this notices.
async fn prepare(owner: &str, pet: &Mob) {
    let id = pet.as_entity().get_id();
    let known = {
        let mut prepared = PREPARED.lock().unwrap_or_else(PoisonError::into_inner);
        prepared.get_or_insert_with(HashMap::new).insert(owner.to_string(), id)
    };
    if known == Some(id) {
        return;
    }
    pet.clear_ai_goals().await;
    // Clearing the goals does not end a walk that has begun.
    pet.stop_navigation();
    pet.add_ai_goal(0, BuiltinAiGoal::Swim);
    pet.add_ai_goal(1, BuiltinAiGoal::LookAtPlayer(LOOK_RANGE));
}
```

`on_load` starts the task:

```rust
        scheduler::schedule_repeating_task(follow::PERIOD_TICKS, follow::PERIOD_TICKS, follow::tick);
```

## Spawning, and finding it again

There is no list of pets to save. The owner is stored on the mob, and the mobs near the player are
asked for it:

```rust
/// The player's pets in range. Only mobs in loaded chunks are in the world.
pub async fn near(player: &Player) -> Vec<Mob> {
    let (x, y, z) = player.get_position();
    let id = player.get_id().to_string();
    let world = player.get_world();
    let mut pets = Vec::new();
    for entity in world.get_entities_in_box((x - RANGE, y - RANGE, z - RANGE), (x + RANGE, y + RANGE, z + RANGE)) {
        if owner(&entity).await.is_some_and(|owner| owner == id) {
            pets.extend(entity.as_mob());
        }
    }
    pets
}
```

```rust
    let entity = world.spawn_entity(KIND, player.get_position()).await;
    // A handle that looks fine comes back even when another plugin cancelled the spawn.
    if world.get_entity_by_uuid(entity.get_uuid()).is_none() {
        return Err("A pet cannot appear here.");
    }
    entity.set_string(NAMESPACE, OWNER, &player.get_id().to_string()).await;
    // A mob with a name does not despawn when players are far away.
    entity.set_custom_name(TextComponent::text(&format!("{}'s pet", player.get_name())));
    entity.set_custom_name_visible(true);
    entity.set_invulnerable(true);
    Ok("A pet joins you.")
```

## Clicking

```rust
/// Right-clicking a pet makes it wait. One right click arrives as two events that look the same,
/// one for each hand: set a state here, never toggle one.
pub struct Wait;

impl EventHandler<PlayerInteractEntityEvent> for Wait {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(click) = event.get() else { return };
        if matches!(click.action, EntityInteractionAction::Attack) {
            return;
        }
        let Some(entity) = click.player.get_world().get_entity_by_id(click.entity_id) else { return };
        let Some(owner) = pet::owner(&entity).await else { return };
        // Nobody feeds, leashes or saddles a pet.
        if event.update(|click| click.cancelled = true).is_err() {
            tracing::error!("the click handler is not registered as blocking and cannot cancel");
        }
        let answer = if owner == click.player.get_id().to_string() {
            if let Some(pet) = entity.as_mob() {
                pet.set_ai_disabled(true);
            }
            "Your pet waits here. /pet calls it."
        } else {
            "This is not your pet."
        };
        // Above the hotbar, where the second one replaces the first
        click.player.show_actionbar(TextComponent::text(answer));
    }
}
```

## Checklist

1. No `AiGoal`. Behaviour of your own runs in a repeating task.
2. Only built-in goals from the table that work.
3. After `spawn_entity` the mob was looked up before anything is said to the player.
4. A mob that must last has a name.
5. Goals are cleared again after a restart, recognised by the changed `get_id()`.
6. The click handler does the same thing when it is called twice.
7. The task searches near players only; it does not go through `get_entities()` of whole worlds.
8. Tested with a restart, and with the owner far away and back.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads | compiled and run on the server |
| The pet follows, waits when clicked, comes when called, cannot be hurt, goes away with `/pet dismiss` | played by the test client |
| After a restart it is where it was, waits, and follows again when called | played by the test client |
| Further than 16 blocks away it is brought to the owner | played by the test client |
| Left behind by a teleport of 3000 blocks and found again on return | played by the test client |
| A second pet made elsewhere: one is left when both are near | played by the test client |
| Another plugin cancels the spawn: the player is told | played by the test client |
| One right click: two events on a cow, one on a villager; the hand; a cancelled click has no `PlayerInteractAtEntityEvent` | played by the test client with separate test code |
| Clicking somebody else's pet | not run: needs two players |
| Stopping the server while the owner is online | not run |
| Bedrock: `/pet` and `/pet dismiss` answer | played by the Bedrock test client; what the pet looks like and clicking it are not run |
| `set_attribute_base`, `set_equipment`, `set_health` | run: the server reports the new values. Their effect on a client was not checked |
| Wolves, cats, foxes, shulkers and endermen with their own data; riding; leashes | not run |
