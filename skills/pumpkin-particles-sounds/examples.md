# Pumpkin Particles and Sounds: Examples

## Example 1: "My dust particles do not show up"

Cause: dust was sent with the plain call. It has no argument for the colour and the size that a
dust particle needs, and the server sends nothing at all: no error, no log line.

```rust,bad
// Compiles, runs, and no client is sent anything.
world.spawn_particle(Particle::Dust, position, (0.0, 0.0, 0.0), 0.0, 10);
```

Fix: build the extra data and use the raw call.

```rust
/// The extra data of `Particle::Dust` as the Java protocol writes it: the colour as 0xRRGGBB,
/// then the size, both big-endian.
fn dust(rgb: u32, size: f32) -> Vec<u8> {
    [rgb.to_be_bytes(), size.to_be_bytes()].concat()
}
```

```rust
        world.spawn_particle_raw(Particle::Dust, false, point, NO_SPREAD, 0.0, 1, &colour);
```

Other particles that carry data (a block, an item, a colour transition) were not tried. Try one
on a server before building on it.

## Example 2: "Play a sound when a player earns a reward"

Request: "The player who earns it hears a ding; when the jackpot falls, everyone around hears a bell."

For the one player:

```rust
/// Heard by this player only, where the player stands.
pub fn ding(player: &Player) {
    // The category is the volume slider of the client that applies, not who hears it.
    player.play_sound(Sound::EntityExperienceOrbPickup, SoundCategory::Players, NORMAL, NORMAL);
}
```

For everyone near the place:

```rust
/// Heard by every player of the world who is near `at`. A player far away is not sent it at all.
pub fn bell(world: &World, at: (f64, f64, f64)) {
    // The position comes third here and first in `Player::play_sound_at`.
    world.play_sound(Sound::BlockNoteBlockPling, SoundCategory::Records, at, NORMAL, LOW_PITCH);
}
```

Mind the argument order when changing one into the other: `world.play_sound` takes the position
third, `player.play_sound_at` takes it first. A world sound is not sent to players far away, so a
server-wide announcement is a loop over `server.get_all_players()` with `play_sound` for each.

## Example 3: A shape made of particles

Request: "Draw a circle around the player."

One call is one packet with one position, so a shape is a loop over its points.

```rust
/// Points on a level circle around `centre`.
fn circle(centre: Position, radius: f64, points: u32) -> impl Iterator<Item = Position> {
    let (x, y, z) = centre;
    (0..points).map(move |index| {
        let angle = TAU * f64::from(index) / f64::from(points);
        (x + radius * angle.cos(), y, z + radius * angle.sin())
    })
}
```

- A line between two points is the same idea: step from one to the other in equal parts.
- Keep the number of points low: every point is a packet to every player of the world, also to
  those far away.
- Particles last a moment. A shape that should stay is drawn again by a repeating task, a few
  times a second at most, and the task is cancelled when the shape is no longer needed. The
  repeating task is not part of this template.

## Example 4: "Bedrock players do not notice the effect"

Cause: none of the sound and particle calls sends anything to a Bedrock player.

Fix: say the same thing in a way that reaches them too. The template answers every effect with a
chat line:

```rust
            Effect::Ding => {
                sound::ding(&player);
                "Only you heard that."
            }
```

An action bar text or a title works as well. Treat sounds and particles as decoration for Java
players, never as the only signal.
