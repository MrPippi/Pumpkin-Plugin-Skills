---
name: pumpkin-particles-sounds
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡播放音效與顯示粒子：只給一位玩家或給附近所有人、停止音效、畫粒子圓環、有顏色的粉塵粒子。Use when a Pumpkin plugin plays a sound, stops sounds, spawns particles or draws a shape with them, when a dust or other coloured particle does not show up, when a sound is not heard far away, or when Bedrock players see and hear nothing. Uses play_sound, stop_sound, spawn_particles, spawn_particle and spawn_particle_raw of pumpkin-plugin-api. Not for Paper/Spigot/Bukkit (World.playSound, spawnParticle, Particle.DustOptions) and not for boss bars, titles or chat."
---

# Pumpkin Particles and Sounds

## Purpose

Play sounds and show particles from a plugin, for one player or for everyone near a place. The
calls are simple; what goes wrong is quiet: a dust particle sent the plain way never arrives, the
player and the world variant of the same call take their arguments in a different order, and a
Bedrock player is sent none of it. The project in `assets/template/` plays a private sound, a
sound for everyone nearby, stops sounds, shows private sparks and draws a ring of coloured dust.
It is compiled, loaded into the pinned server release, and played by a test client that prints
the sound and particle packets it is sent.

## Triggers

- 播放音效、提示音、停止音效 / play a sound, notification sound, stop sounds
- 粒子效果、粒子圓環、粒子軌跡 / particle effect, particle ring, particle trail
- 彩色粉塵、粉塵粒子不顯示 / coloured dust, dust particle does not show
- 遠處聽不到、Bedrock 玩家看不到粒子 / not heard far away, Bedrock players see no particles
- `play_sound`, `stop_sound`, `spawn_particles`, `spawn_particle`, `spawn_particle_raw`, `Sound`, `Particle`

## When not to use

- Text on the screen (title, action bar, boss bar, sidebar): that is another kind of display.
- A block or an entity that stays in the world: particles are gone after a moment.
- Paper, Spigot or Bukkit: `World.playSound`, `spawnParticle` and `Particle.DustOptions` do not exist here.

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
| Effect | yes | Which sound or which particle, and where |
| Audience | no | One player, or everyone in the world near the place |

## The calls

A position is `(f64, f64, f64)`. `Sound` and `SoundCategory` are in `host::sounds`, `Particle` in
`particles`. A variant is the registry name in camel case: `block.note_block.pling` is
`Sound::BlockNoteBlockPling`, `happy_villager` is `Particle::HappyVillager`.

| For | Call | Arguments in order |
|---|---|---|
| One player, at the player | `player.play_sound` | sound, category, volume, pitch |
| One player, at a place | `player.play_sound_at` | **position**, sound, category, volume, pitch |
| The world | `world.play_sound` | sound, category, **position**, volume, pitch |
| One player | `player.spawn_particles` | particle, position, **count (`u32`)**, spread, speed |
| The world | `world.spawn_particle` | particle, position, spread, speed, **count (`i32`)** |
| The world, with extra data | `world.spawn_particle_raw` | particle, far, position, spread, speed, count, data |
| One player | `player.stop_sound(sound, category)`, `player.stop_all_sounds()` | each `Option`; `None` means any |

That the player calls reach that player only and the world calls every player of the world is
what the crate documents (source only: the test has one client).

## What the server does

| Fact | Consequence | Checked |
|---|---|---|
| The player and the world variant of a call order their arguments differently, and the count is `u32` in one and `i32` in the other | Copying a call from one to the other compiles only by accident. Read the table above | compiled |
| `world.spawn_particle(Particle::Dust, ...)` sends nothing: no particle packet arrives and nothing is logged | Dust needs a colour and a size, which only `spawn_particle_raw` can carry | run (client view) |
| The extra data of dust is the colour as `0xRRGGBB` and then the size, both big-endian: 8 bytes | Build it as `dust` below does. A client was sent red dust of size 1.0 for `00 FF 00 00 3F 80 00 00` | run (client view) |
| Other particles with extra data (`Block`, `Item`, `DustColorTransition`, `Vibration`, `EntityEffect` and more) | Expect the same; their bytes follow the Java protocol and were not tried | unverified |
| A world sound 1000 blocks from the player is not sent to that player | A sound is local: play it where the listeners are, or per player with `player.play_sound`. The distance where it stops was not measured | run (1000 blocks) |
| World particles 1000 blocks away **are** sent | The server does not filter them by distance; a large effect costs every player of the world a packet per call | run (1000 blocks) |
| The `far` flag of `spawn_particle_raw` arrives as the client's long-distance flag | Leave it `false` unless the effect must be seen from far away | run (flag); how it is drawn not run |
| A count of 0 is sent as count 0 | Vanilla clients read count 0 as one particle that moves along the spread vector | run (packet); the movement is unverified |
| One call is one packet; a shape is one call per point | Keep shapes small and do not redraw them every tick for nothing | run (16 points, 16 packets) |
| `stop_sound(None, None)` and `stop_all_sounds()` send the same: stop everything | They also end sounds the plugin did not start | run (packet); which sounds a client then ends not run |
| A plain sound call gets a new random seed each time; `play_sound_with_seed` sends the given one | The seed picks among the variations of a sound. Use the seeded call when every listener must hear the same one | run (seed in the packet) |
| `play_entity_sound` takes the entity id as `i32`; `Entity::get_id` returns `u32` | Cast it. The sound then follows the entity | compiled; run (packet) |
| `play_custom_sound` sends the name as given, with no fixed range | The client needs a resource pack with that sound; without one it plays nothing | run (packet); with a resource pack not run |
| `server.list_sounds()` returns 2049 entries, named without `minecraft:` (`block.note_block.pling`) | Use it to check a name from a configuration file | run |
| A Bedrock player is sent nothing by any of these calls: no sound, no particle | Do not carry information by sound or particle alone | run (headless Bedrock client, all packets logged) |

## Sounds

```rust
/// Heard by this player only, where the player stands.
pub fn ding(player: &Player) {
    // The category is the volume slider of the client that applies, not who hears it.
    player.play_sound(Sound::EntityExperienceOrbPickup, SoundCategory::Players, NORMAL, NORMAL);
}

/// Heard by every player of the world who is near `at`. A player far away is not sent it at all.
pub fn bell(world: &World, at: (f64, f64, f64)) {
    // The position comes third here and first in `Player::play_sound_at`.
    world.play_sound(Sound::BlockNoteBlockPling, SoundCategory::Records, at, NORMAL, LOW_PITCH);
}

/// Stops everything this player hears, also sounds the plugin did not start.
pub fn quiet(player: &Player) {
    player.stop_all_sounds();
}
```

Volume 1.0 and pitch 1.0 are normal. What a volume above 1.0 does to the distance was not run.

## Particles without extra data

```rust
/// Seen by this player only. Here the count comes before the spread and is a `u32`;
/// in `World::spawn_particle` it comes last and is an `i32`.
pub fn sparkle(player: &Player) {
    let (x, y, z) = player.get_position();
    player.spawn_particles(Particle::HappyVillager, (x, y + HEAD_HEIGHT, z), SPARKS, SPARK_SPREAD, SPARK_SPEED);
}
```

The spread is how far the particles scatter from the position on each axis. What the speed does
depends on the particle kind.

## Coloured dust and a shape

```rust
/// The extra data of `Particle::Dust` as the Java protocol writes it: the colour as 0xRRGGBB,
/// then the size, both big-endian.
fn dust(rgb: u32, size: f32) -> Vec<u8> {
    [rgb.to_be_bytes(), size.to_be_bytes()].concat()
}

/// Points on a level circle around `centre`.
fn circle(centre: Position, radius: f64, points: u32) -> impl Iterator<Item = Position> {
    let (x, y, z) = centre;
    (0..points).map(move |index| {
        let angle = TAU * f64::from(index) / f64::from(points);
        (x + radius * angle.cos(), y, z + radius * angle.sin())
    })
}

/// A ring of coloured dust around the player, for everyone in the world.
pub fn ring(world: &World, player: &Player) {
    let (x, y, z) = player.get_position();
    let colour = dust(RING_COLOUR, RING_SIZE);
    for point in circle((x, y + RING_HEIGHT, z), RING_RADIUS, RING_POINTS) {
        // `spawn_particle` has no argument for the colour, and dust sent with it never arrives:
        // dust goes through the raw call. `false`: not shown from far away.
        world.spawn_particle_raw(Particle::Dust, false, point, NO_SPREAD, 0.0, 1, &colour);
    }
}
```

## Asking for a player

```rust
        // A sound or a particle needs a place; the console has none.
        let Some(player) = sender.as_player() else {
            return Err(CommandError::CommandFailed(TextComponent::text("Only a player can use /fx.")));
        };
```

## Checklist

1. The argument order was read from the table for the variant used, player or world.
2. Dust goes through `spawn_particle_raw` with 8 bytes of data.
3. Any other particle with extra data was tried on a server before relying on it.
4. A world sound is played where the listeners are.
5. A shape has no more points than it needs and is not redrawn without reason.
6. `stop_all_sounds` is used knowing it also stops sounds the plugin did not start.
7. Nothing a Bedrock player must know is told by sound or particle alone.
8. Looked at and listened to from a real client: a test client only shows that packets arrive.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles and loads; the console is refused | compiled and run on the server |
| A private sound, a world sound and stopping all sounds arrive with sound, category, position, volume and pitch | played by the test client, which prints the packets it is sent |
| Private sparks arrive with kind, count, position, spread and speed | played by the test client |
| The dust ring arrives as dust of the given colour and size at the points of the circle | played by the test client (two of the 16 points are checked) |
| Dust without extra data does not arrive; with it, it does | played by the test client |
| A far world sound is not sent, far world particles are; count 0; the far flag | played by the test client |
| `play_sound_at`, custom sounds, the three ways to stop, seeded and entity sounds, `list_sounds` | played by the test client |
| Who else receives a player call or a world call | not run: one test client |
| How anything sounds or looks; resource pack sounds; volume above 1.0 | not run: the test client prints packets, it does not render or play |
| Particles with extra data other than dust | not run |
| Bedrock: none of the template's five effects sends a sound or particle packet | played by a headless Bedrock client; a real Bedrock client was not tried |
