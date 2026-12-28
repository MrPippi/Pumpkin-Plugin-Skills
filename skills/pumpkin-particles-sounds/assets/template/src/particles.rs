//! Particles: a kind that needs no extra data, and coloured dust, which does.

use std::f64::consts::TAU;

use pumpkin_plugin_api::{Player, World, particles::Particle};

type Position = (f64, f64, f64);

const HEAD_HEIGHT: f64 = 1.8;
const SPARKS: u32 = 12;
/// How far the sparks scatter from the position on each axis.
const SPARK_SPREAD: Position = (0.4, 0.3, 0.4);
const SPARK_SPEED: f32 = 0.02;

const RING_POINTS: u32 = 16;
const RING_RADIUS: f64 = 1.5;
const RING_HEIGHT: f64 = 0.2;
const RING_COLOUR: u32 = 0x00FF_AA00;
const RING_SIZE: f32 = 1.5;
const NO_SPREAD: Position = (0.0, 0.0, 0.0);

/// Seen by this player only. Here the count comes before the spread and is a `u32`;
/// in `World::spawn_particle` it comes last and is an `i32`.
pub fn sparkle(player: &Player) {
    let (x, y, z) = player.get_position();
    player.spawn_particles(Particle::HappyVillager, (x, y + HEAD_HEIGHT, z), SPARKS, SPARK_SPREAD, SPARK_SPEED);
}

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
