//! Changes to damage: who may hurt whom, and how much.

use pumpkin_plugin_api::{
    Player, Server, TextComponent, World,
    events::{EntityDamageByEntityEvent, EntityDamageEvent, EventHandler, EventRef},
};

use crate::{credit, pvp};

/// A guarded player keeps at least this much health.
const LEFT: f32 = 1.0;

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
            None => return,
            // Your own arrow can come down on you.
            Some(victim) if victim.get_id().to_string() == attacker.get_id().to_string() => return,
            Some(victim) if pvp::agreed(&attacker).await && pvp::agreed(&victim).await => {
                credit::note(&attacker, &victim);
                return;
            }
            Some(_) => {
                attacker.send_system_message(TextComponent::text("No PvP here."), false);
                event.update(|hit| hit.cancelled = true)
            }
        };
        if result.is_err() {
            tracing::error!("the handler must be registered as blocking");
        }
    }
}

/// Lowers what would kill a guarded player.
pub struct Guard;

impl EventHandler<EntityDamageEvent> for Guard {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDamageEvent>) {
        let Ok(hit) = event.get() else { return };
        let Some(player) = player(&server, &hit.target_world, hit.entity_id) else { return };
        if !pvp::guarded(&player).await {
            return;
        }
        // This runs before armour takes its part off, so the player may keep a little more.
        let most = (player.get_health() - LEFT).max(0.0);
        if hit.damage > most && event.update(|hit| hit.damage = most).is_err() {
            tracing::error!("the handler must be registered as blocking");
        }
    }
}
