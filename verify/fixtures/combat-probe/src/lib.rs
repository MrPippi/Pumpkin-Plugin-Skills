//! Test fixture: logs the events of a fight in the order they arrive. `/fight <word>` says what is
//! done with them from then on, or puts up an opponent. It is no negative control: it must load.
use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicBool, Ordering},
};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent, World,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{
        EntityDamageByBlockEvent, EntityDamageByEntityEvent, EntityDamageEvent, EntityDeathEvent, EntityKnockbackEvent, EventHandler, EventPriority, EventRef,
        PlayerDeathEvent, PlayerInteractEntityEvent, ProjectileHitEvent,
    },
    host::{
        common::BlockPos,
        entity_types::EntityType,
        event::EntityInteractionAction,
        world::BlockFlags,
    },
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");
const FLOOR_Y: i32 = 199;
const RADIUS: i32 = 12;
const HEADROOM: i32 = 4;

/// `off` watches only; the other modes change the events, see the handlers.
const MODES: &[&str] = &["off", "cancel", "cancelfirst", "zero", "double", "negative", "nopush", "nodeath", "keep", "message"];
const ACTS: &[&str] = &["hard", "floor", "cow", "skeleton", "cactus", "clear", "health"];

static MODE: Mutex<&str> = Mutex::new("off");
/// `/fight hard`: the next hit by an entity does 100 damage.
static HARD: AtomicBool = AtomicBool::new(false);

fn mode() -> &'static str {
    *MODE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn name(server: &Server, world: &World, id: i32) -> String {
    let Some(entity) = world.get_entity_by_id(id) else { return format!("unknown {id}") };
    let health = entity.as_living().map_or(String::new(), |living| format!("({:.1})", living.get_health()));
    // An entity does not become a player by itself: ask the server for one with its UUID
    match server.get_player_by_uuid(entity.get_uuid()) {
        Some(player) => player.get_name() + &health,
        None => format!("{:?}{health}", entity.get_type()),
    }
}

struct Watch;

impl EventHandler<EntityDamageEvent> for Watch {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDamageEvent>) {
        let Ok(hit) = event.get() else { return };
        // The world has mobs of its own
        if hit.target_world.get_entity_by_id(hit.entity_id).is_none_or(|entity| entity.get_position().1 < 190.0) {
            return;
        }
        tracing::info!("event damage {} {:?} {:.1}", name(&server, &hit.target_world, hit.entity_id), hit.damage_type, hit.damage);
        if mode() == "cancelfirst" {
            let _ = event.update(|hit| hit.cancelled = true);
        }
    }
}

/// Runs after the handlers of every plugin, whichever was loaded first, and sees what they left.
struct Last;

impl EventHandler<EntityDamageEvent> for Last {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDamageEvent>) {
        let Ok(hit) = event.get() else { return };
        if hit.target_world.get_entity_by_id(hit.entity_id).is_none_or(|entity| entity.get_position().1 < 190.0) {
            return;
        }
        tracing::info!("event last damage {} {:?} {:.1}", name(&server, &hit.target_world, hit.entity_id), hit.damage_type, hit.damage);
    }
}

impl EventHandler<EntityDamageByEntityEvent> for Watch {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDamageByEntityEvent>) {
        let Ok(hit) = event.get() else { return };
        let shooter = hit.shooter_uuid.map(|id| match server.get_player_by_uuid(id) {
            Some(player) => player.get_name(),
            None => hit.target_world.get_entity_by_uuid(id).map_or("unknown".to_string(), |entity| format!("{:?}", entity.get_type())),
        });
        tracing::info!(
            "event by-entity {} from {} shooter {shooter:?} {:.1} cause {}",
            name(&server, &hit.target_world, hit.entity_id),
            name(&server, &hit.target_world, hit.damager_id),
            hit.damage,
            hit.cause.chars().take(40).collect::<String>()
        );
        if HARD.swap(false, Ordering::Relaxed) {
            let _ = event.update(|hit| hit.damage = 100.0);
        }
        let _ = event.update(|hit| match mode() {
            "cancel" => hit.cancelled = true,
            "zero" => hit.damage = 0.0,
            "double" => hit.damage *= 2.0,
            "negative" => hit.damage = -5.0,
            _ => {}
        });
    }
}

impl EventHandler<EntityDamageByBlockEvent> for Watch {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDamageByBlockEvent>) {
        let Ok(hit) = event.get() else { return };
        let block = hit.damager_pos.map(|pos| hit.target_world.get_block(pos).name);
        tracing::info!("event by-block {} from {block:?} {:.1}", name(&server, &hit.target_world, hit.entity_id), hit.damage);
    }
}

impl EventHandler<EntityKnockbackEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityKnockbackEvent>) {
        tracing::info!("event push");
        if mode() == "nopush" {
            let _ = event.update(|push| push.cancelled = true);
        }
    }
}

impl EventHandler<EntityDeathEvent> for Watch {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDeathEvent>) {
        let Ok(death) = event.get() else { return };
        let player = server.get_all_players().into_iter().find(|player| player.as_entity().get_id().cast_signed() == death.entity_id);
        tracing::info!("event death of {}", player.map_or("a mob".to_string(), |player| player.get_name()));
    }
}

impl EventHandler<PlayerDeathEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerDeathEvent>) {
        let Ok(death) = event.get() else { return };
        tracing::info!("event player-death {} {:?} keep={}", death.player.get_name(), death.death_message.get_text(), death.keep_inventory);
        let _ = event.update(|death| match mode() {
            "nodeath" => death.cancelled = true,
            "keep" => death.keep_inventory = true,
            "message" => death.death_message = TextComponent::text("Somebody is gone."),
            _ => {}
        });
    }
}

impl EventHandler<ProjectileHitEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, ProjectileHitEvent>) {
        let Ok(hit) = event.get() else { return };
        tracing::info!("event projectile hit entity={}", hit.hit_entity_id.is_some());
    }
}

impl EventHandler<PlayerInteractEntityEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(click) = event.get() else { return };
        if matches!(click.action, EntityInteractionAction::Attack) {
            tracing::info!("event attack by {}", click.player.get_name());
        }
    }
}

struct SetMode(&'static str);

impl CommandHandler for SetMode {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        *MODE.lock().unwrap_or_else(PoisonError::into_inner) = self.0;
        sender.send_message(TextComponent::text(&format!("fight mode {}", self.0)));
        Ok(1)
    }
}

async fn act(word: &str, sender: &CommandSender, server: Server) -> Option<String> {
    let player = sender.as_player()?;
    let world = player.get_world();
    Some(match word {
        "hard" => {
            HARD.store(true, Ordering::Relaxed);
            "next hit".to_string()
        }
        "floor" => {
            for (x, z) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
                world.set_chunk_force_loaded(x, z, true);
                world.load_chunk(x, z, true).await;
            }
            for x in -RADIUS..=RADIUS {
                for z in -RADIUS..=RADIUS {
                    for dy in 0..=HEADROOM {
                        let block = if dy == 0 { "stone" } else { "air" };
                        world.set_block_by_name(BlockPos { x, y: FLOOR_Y + dy, z }, block.to_string(), BlockFlags::NOTIFY_LISTENERS).await;
                    }
                }
            }
            player.teleport((0.5, f64::from(FLOOR_Y + 1), 0.5), None, None, world).await;
            "built".to_string()
        }
        "cow" => {
            let cow = world.spawn_entity(EntityType::Cow, (2.5, 200.0, 0.5)).await;
            cow.as_mob()?.set_ai_disabled(true);
            name(&server, &world, cow.get_id().cast_signed())
        }
        "skeleton" => {
            let skeleton = world.spawn_entity(EntityType::Skeleton, (8.5, 200.0, 0.5)).await;
            skeleton.set_custom_name(TextComponent::text("Archer"));
            // Out of the sun
            for x in 6..=11 {
                for z in -2..=3 {
                    world.set_block_by_name(BlockPos { x, y: 204, z }, "stone".to_string(), BlockFlags::NOTIFY_LISTENERS).await;
                }
            }
            "up".to_string()
        }
        "cactus" => {
            world.set_block_by_name(BlockPos { x: 1, y: 200, z: 0 }, "cactus".to_string(), BlockFlags::empty()).await;
            player.teleport((0.8, 200.0, 0.5), None, None, world).await;
            "touching".to_string()
        }
        "clear" => {
            for entity in world.get_entities_in_box((-20.0, 190.0, -20.0), (20.0, 220.0, 20.0)) {
                if entity.get_type() != EntityType::Player {
                    entity.remove();
                }
            }
            "clear".to_string()
        }
        "health" => {
            let mut all: Vec<_> = world
                .get_entities_in_box((-20.0, 190.0, -20.0), (20.0, 220.0, 20.0))
                .iter()
                .filter(|entity| entity.is_living())
                .map(|entity| name(&server, &world, entity.get_id().cast_signed()))
                .collect();
            all.sort();
            all.join(" ")
        }
        other => format!("unknown word {other}"),
    })
}

struct Act(&'static str);

impl CommandHandler for Act {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let answer = act(self.0, &sender, server).await.unwrap_or_else(|| "error".to_string());
        sender.send_message(TextComponent::text(&format!("fight {}: {answer}", self.0)));
        Ok(1)
    }
}

struct CombatProbe;

impl Plugin for CombatProbe {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: Vec::new(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_event_handler::<PlayerInteractEntityEvent, _>(Watch, EventPriority::Lowest, true);
        context.register_event_handler::<ProjectileHitEvent, _>(Watch, EventPriority::Lowest, true);
        context.register_event_handler::<EntityDamageEvent, _>(Watch, EventPriority::Lowest, true);
        context.register_event_handler::<EntityDamageEvent, _>(Last, EventPriority::Normal, false);
        context.register_event_handler::<EntityDamageByEntityEvent, _>(Watch, EventPriority::Lowest, true);
        context.register_event_handler::<EntityDamageByBlockEvent, _>(Watch, EventPriority::Lowest, true);
        context.register_event_handler::<EntityKnockbackEvent, _>(Watch, EventPriority::Lowest, true);
        context.register_event_handler::<EntityDeathEvent, _>(Watch, EventPriority::Lowest, true);
        context.register_event_handler::<PlayerDeathEvent, _>(Watch, EventPriority::Lowest, true);

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /fight".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let mut command = Command::new(&["fight".to_string()], "Watch or change a fight");
        for word in MODES {
            command = command.then(CommandNode::literal(word).execute(SetMode(word)));
        }
        for word in ACTS {
            command = command.then(CommandNode::literal(word).execute(Act(word)));
        }
        context.register_command(command, USE.to_string()).await;
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(CombatProbe);
