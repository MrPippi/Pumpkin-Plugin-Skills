//! Changes to damage: who may hurt whom, and how much.

use pumpkin_plugin_api::{
    Player, Server, TextComponent, World,
    events::{EntityDamageByEntityEvent, EntityDamageEvent, EventHandler, EventRef},
    host::damage_types::DamageType,
};

use crate::{credit, pvp};

/// Players do this many times the damage to everything that is not a player.
const AGAINST_MOBS: f32 = 1.5;
/// A fall leaves a player at least this much health.
const LEFT_BY_A_FALL: f32 = 1.0;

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

/// Cancels hits between players who have not both agreed to fight, and changes the others.
pub struct Hits;

impl EventHandler<EntityDamageByEntityEvent> for Hits {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDamageByEntityEvent>) {
        let Ok(hit) = event.get() else { return };
        if hit.cancelled {
            return;
        }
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
        if result.is_err() {
            tracing::error!("the handler must be registered as blocking");
        }
    }
}

/// Falls hurt players but do not kill them, unless somebody is fighting them.
pub struct Falls;

impl EventHandler<EntityDamageEvent> for Falls {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDamageEvent>) {
        let Ok(hit) = event.get() else { return };
        if !matches!(hit.damage_type, DamageType::Fall) {
            return;
        }
        let Some(player) = player(&server, &hit.target_world, hit.entity_id) else { return };
        if credit::in_fight(&player) {
            return;
        }
        // This runs before armour takes its part off, so the player may keep a little more.
        let most = (player.get_health() - LEFT_BY_A_FALL).max(0.0);
        if hit.damage > most && event.update(|hit| hit.damage = most).is_err() {
            tracing::error!("the handler must be registered as blocking");
        }
    }
}
