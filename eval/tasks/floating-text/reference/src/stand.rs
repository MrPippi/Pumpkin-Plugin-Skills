//! An item stand: a turning item, and an invisible box around it that takes the clicks. The item
//! itself cannot be clicked: no display entity can.

use std::{
    collections::HashMap,
    f32::consts::PI,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicU8, Ordering},
    },
};

use pumpkin_plugin_api::{
    EntityDisplayExt, ItemStack, Player, Server, TextComponent, TransformationBuilder,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    events::{EventHandler, EventRef, PlayerInteractEntityEvent},
    host::{entity_types::EntityType, event::EntityInteractionAction, world::Entity},
};

use crate::{PERIOD_TICKS, answer, failed, marks, only_player};

/// Middle of the item above the ground, and the size of the box that takes the clicks.
const ITEM_HEIGHT: f64 = 1.0;
const BOX_WIDTH: f32 = 1.0;
const BOX_HEIGHT: f32 = 1.6;
/// Two clicks closer together than this many ticks are one.
const CLICK_TICKS: i32 = 4;

/// Eighths of two full turns: a rotation is only back at the same four numbers after two.
static STEP: AtomicU8 = AtomicU8::new(0);
static LAST_CLICK: Mutex<Option<HashMap<String, i32>>> = Mutex::new(None);
/// How often each item was clicked, by the UUID of its box.
static COUNTS: Mutex<Option<HashMap<String, u32>>> = Mutex::new(None);

async fn place(player: &Player, item: ItemStack) -> Option<()> {
    let world = player.get_world();
    let (x, y, z) = player.get_position();
    let (id, key) = (format!("stand {x} {y} {z}"), item.get_registry_key().await);

    let entity = marks::spawn(&world, EntityType::Interaction, (x, y, z), &id, &key).await?;
    let target = entity.as_interaction()?;
    target.set_width(BOX_WIDTH);
    target.set_height(BOX_HEIGHT);
    // Lets the player's arm swing on a click.
    target.set_response(true);

    let entity = marks::spawn(&world, EntityType::ItemDisplay, (x, y + ITEM_HEIGHT, z), &id, &key).await?;
    refresh(&entity).await;
    Some(())
}

/// Puts the item back if it is missing, and does nothing for other entities. The server saves an
/// item display without its item: after a restart it shows nothing.
pub async fn refresh(entity: &Entity) {
    let Some(display) = entity.as_item_display() else { return };
    if display.get_item().is_some() {
        return;
    }
    if let Some(key) = marks::content(entity).await {
        display.set_item(Some(ItemStack::new(&key, 1))).await;
    }
}

/// Goes on to the next eighth. Once per run of the task, not once per stand.
pub fn next_step() {
    STEP.store((STEP.load(Ordering::Relaxed) + 1) % 8, Ordering::Relaxed);
}

/// Sends the next quarter of the turn. The player's client draws the movement in between.
pub fn turn(entity: &Entity) {
    if entity.as_item_display().is_none() {
        return;
    }
    let Some(display) = entity.as_display() else { return };
    let half_angle = f32::from(STEP.load(Ordering::Relaxed)) * PI / 4.0;
    display.set_interpolation_duration(i32::try_from(PERIOD_TICKS).unwrap_or(0));
    // Also when it is 0 already: receiving it is what starts the movement on the client.
    display.set_interpolation_start(0);
    display.set_transformation(TransformationBuilder::new().left_rotation(0.0, half_angle.sin(), 0.0, half_angle.cos()).build());
}

/// One right click arrives as two equal events.
fn is_repeat(player: &Player) -> bool {
    let now = player.as_entity().get_ticks_lived();
    let mut clicks = LAST_CLICK.lock().unwrap_or_else(PoisonError::into_inner);
    let last = clicks.get_or_insert_with(HashMap::new).insert(player.get_id().to_string(), now);
    last.is_some_and(|last| (0..CLICK_TICKS).contains(&(now - last)))
}

pub struct Click;

impl EventHandler<PlayerInteractEntityEvent> for Click {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(click) = event.get() else { return };
        if matches!(click.action, EntityInteractionAction::Attack) {
            return;
        }
        let Some(entity) = click.player.get_world().get_entity_by_id(click.entity_id) else { return };
        if entity.as_interaction().is_none() {
            return;
        }
        if marks::content(&entity).await.is_none() || is_repeat(&click.player) {
            return;
        }
        let count = {
            let mut counts = COUNTS.lock().unwrap_or_else(PoisonError::into_inner);
            let count = counts.get_or_insert_with(HashMap::new).entry(entity.get_uuid().to_string()).or_insert(0);
            *count += 1;
            *count
        };
        click.player.send_system_message(TextComponent::text(&format!("Click {count}")), false);
    }
}

pub struct Place;

impl CommandHandler for Place {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let player = only_player(&sender)?;
        let Some(item) = player.get_inventory().get_main_hand() else {
            return Err(failed("Hold the item to show."));
        };
        place(&player, item).await.ok_or_else(|| failed("A stand cannot appear here."))?;
        answer(&sender, "Item placed.");
        Ok(1)
    }
}
