//! Test fixture: `/mob <word>` makes one call on the mob spawned last and answers what the server
//! reports. It also logs the entity events. It is no negative control: it must load.
mod acts;
mod goals;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{
        EntityDamageEvent, EntityDeathEvent, EntityRemoveEvent, EntitySpawnEvent, EntityTargetEvent, EventHandler, EventPriority, EventRef,
        PlayerInteractAtEntityEvent, PlayerInteractEntityEvent,
    },
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

/// Events lower than the platform are not logged.
const FLOOR: f64 = 199.0;

/// Whether spawns, damage and clicks are cancelled: `/mob nospawn`, `/mob nodamage`, `/mob noclick`.
static NO_SPAWN: AtomicBool = AtomicBool::new(false);
static NO_DAMAGE: AtomicBool = AtomicBool::new(false);
static NO_CLICK: AtomicBool = AtomicBool::new(false);
/// How many clicks on a mob arrived: `/mob clicks`.
static CLICKS: AtomicU32 = AtomicU32::new(0);
/// How many of them the event that knows the hand reported, for each hand: `/mob hands`.
static MAIN_HAND: AtomicU32 = AtomicU32::new(0);
static OFF_HAND: AtomicU32 = AtomicU32::new(0);

struct Act(&'static str);

impl CommandHandler for Act {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let answer = match self.0 {
            "nospawn" => {
                NO_SPAWN.store(true, Ordering::Relaxed);
                Ok("spawns cancelled".to_string())
            }
            "nodamage" => {
                NO_DAMAGE.store(true, Ordering::Relaxed);
                Ok("damage cancelled".to_string())
            }
            "noclick" => {
                NO_CLICK.store(true, Ordering::Relaxed);
                Ok("clicks cancelled".to_string())
            }
            "clicks" => Ok(CLICKS.load(Ordering::Relaxed).to_string()),
            "hands" => Ok(format!("main {} off {}", MAIN_HAND.load(Ordering::Relaxed), OFF_HAND.load(Ordering::Relaxed))),
            word => match sender.as_player() {
                Some(player) => acts::act(word, player).await,
                None => Err("only a player".to_string()),
            },
        };
        let text = answer.unwrap_or_else(|error| format!("error {error}"));
        sender.send_message(TextComponent::text(&format!("mob {}: {text}", self.0)));
        Ok(1)
    }
}

struct Watch;

impl EventHandler<EntitySpawnEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntitySpawnEvent>) {
        let Ok(spawn) = event.get() else { return };
        // The world spawns mobs of its own: only the ones on the platform matter
        if spawn.position.1 < FLOOR {
            return;
        }
        tracing::info!("event spawn {:?}", spawn.entity_type);
        if NO_SPAWN.load(Ordering::Relaxed) {
            let done = event.update(|spawn| spawn.cancelled = true).is_ok();
            tracing::info!("event spawn cancelled: {done}");
        }
    }
}

impl EventHandler<EntityDamageEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityDamageEvent>) {
        let Ok(damage) = event.get() else { return };
        // Not the mobs of the world, which burn in lava and in the sun far below
        let high = damage.target_world.get_entity_by_id(damage.entity_id).is_some_and(|entity| entity.get_position().1 >= FLOOR);
        if !high {
            return;
        }
        tracing::info!("event damage {} {:?}", damage.damage, damage.damage_type);
        if NO_DAMAGE.load(Ordering::Relaxed) {
            let done = event.update(|damage| damage.cancelled = true).is_ok();
            tracing::info!("event damage cancelled: {done}");
        }
    }
}

impl EventHandler<EntityDeathEvent> for Watch {
    async fn handle(&self, server: Server, event: EventRef<'_, EntityDeathEvent>) {
        let Ok(death) = event.get() else { return };
        let kind = server
            .get_world_by_name("minecraft:overworld")
            .and_then(|world| world.get_entity_by_id(death.entity_id))
            .map(|entity| format!("{:?}", entity.get_type()));
        tracing::info!("event death {kind:?} exp {}", death.dropped_exp);
    }
}

impl EventHandler<EntityRemoveEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityRemoveEvent>) {
        if let Ok(remove) = event.get() {
            tracing::info!("event remove cause {:?}", remove.cause);
        }
    }
}

impl EventHandler<EntityTargetEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, EntityTargetEvent>) {
        if let Ok(target) = event.get() {
            tracing::info!("event target some={} reason {:?}", target.target_id.is_some(), target.reason);
        }
    }
}

impl EventHandler<PlayerInteractEntityEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(click) = event.get() else { return };
        CLICKS.fetch_add(1, Ordering::Relaxed);
        let entity = click.player.get_world().get_entity_by_id(click.entity_id);
        tracing::info!("event click {:?} on {:?}", click.action, entity.map(|entity| entity.get_type()));
        if NO_CLICK.load(Ordering::Relaxed) {
            let done = event.update(|click| click.cancelled = true).is_ok();
            tracing::info!("event click cancelled: {done}");
        }
    }
}

impl EventHandler<PlayerInteractAtEntityEvent> for Watch {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractAtEntityEvent>) {
        let Ok(click) = event.get() else { return };
        let hand = if click.hand == 0 { &MAIN_HAND } else { &OFF_HAND };
        hand.fetch_add(1, Ordering::Relaxed);
        tracing::info!("event click at with hand {}", click.hand);
    }
}

struct MobProbe;

impl Plugin for MobProbe {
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
        context.register_event_handler::<EntitySpawnEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<EntityDamageEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<EntityDeathEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<EntityRemoveEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<EntityTargetEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<PlayerInteractEntityEvent, _>(Watch, EventPriority::Normal, true);
        context.register_event_handler::<PlayerInteractAtEntityEvent, _>(Watch, EventPriority::Normal, true);

        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /mob".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let mut command = Command::new(&["mob".to_string()], "One call on a mob");
        for word in acts::WORDS {
            command = command.then(CommandNode::literal(word).execute(Act(word)));
        }
        context.register_command(command, USE.to_string()).await;
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }
}

register_plugin!(MobProbe);
