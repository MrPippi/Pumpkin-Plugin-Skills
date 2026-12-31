//! What each word after `/show` does. Each kind of display has one place on the platform.

use std::sync::atomic::Ordering;

use pumpkin_plugin_api::{
    BillboardMode, EntityDisplayExt, ItemDisplayMode, ItemStack, Player, Server, TextComponent, TextDisplayEntityExt, TransformationBuilder, World,
    host::{
        common::BlockPos,
        entity_types::EntityType,
        world::{BlockFlags, Entity, get_block_by_name, get_default_state_from_block_id},
    },
    persistent_data::PersistentDataHolder,
};

pub const WORDS: &[&str] = &[
    "floor", "away", "back", "text", "retext", "style", "item", "noitem", "mode", "block", "blockid", "spin", "glide", "move", "box", "widen", "stand", "name", "tag",
    "find", "clicked", "remove", "clear", "mount",
];

const FLOOR_Y: i32 = 199;
const RADIUS: i32 = 12;
const HEADROOM: i32 = 4;
const NAMESPACE: &str = env!("CARGO_PKG_NAME");
const TEXT_AT: (f64, f64, f64) = (3.5, 201.0, 0.5);
const ITEM_AT: (f64, f64, f64) = (3.5, 201.0, 3.5);
const BLOCK_AT: (f64, f64, f64) = (3.5, 201.0, -2.5);
const BOX_AT: (f64, f64, f64) = (2.0, 200.0, 0.5);

/// A stone floor around x 0, z 0 high above the ground, and the player on it.
async fn floor(player: &Player, world: World) {
    for chunk in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
        world.load_chunk(chunk.0, chunk.1, true).await;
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
}

fn here(world: &World) -> Vec<Entity> {
    world.get_entities_in_box((-12.0, 190.0, -12.0), (13.0, 215.0, 13.0))
}

/// The first entity of this kind on the platform.
fn one(world: &World, kind: EntityType) -> Result<Entity, String> {
    here(world).into_iter().find(|entity| entity.get_type() == kind).ok_or_else(|| format!("no {kind:?}"))
}

async fn describe(entity: &Entity) -> String {
    let (x, y, z) = entity.get_position();
    let mut line = format!("{:?} at {x:.1} {y:.1} {z:.1}", entity.get_type());
    if let Some(text) = entity.as_text_display() {
        line += &format!(" text={:?}", text.get_text().get_text());
    }
    if let Some(item) = entity.as_item_display() {
        let held = match item.get_item() {
            Some(stack) => stack.get_registry_key().await,
            None => "nothing".to_string(),
        };
        line += &format!(" item={held}");
    }
    if let Some(block) = entity.as_block_display() {
        line += &format!(" state={}", block.get_block_state_id());
    }
    if let Some(target) = entity.as_interaction() {
        line += &format!(" box={}x{} used={} hit={}", target.get_width(), target.get_height(), target.get_last_interaction().is_some(), target.get_last_attacker().is_some());
    }
    if let Some(tag) = entity.get_string(NAMESPACE, "tag").await {
        line += &format!(" tag={tag}");
    }
    line
}

pub async fn act(word: &str, player: Option<Player>, _server: Server) -> Result<String, String> {
    let player = player.ok_or("only a player")?;
    let world = player.get_world();
    let done = match word {
        "floor" => {
            floor(&player, world).await;
            "built".to_string()
        }
        "away" => {
            player.teleport((3000.5, 250.0, 3000.5), None, None, world).await;
            player.set_allow_flight(true);
            player.set_flying(true);
            "gone".to_string()
        }
        "back" => {
            player.teleport((0.5, f64::from(FLOOR_Y + 1), 0.5), None, None, world).await;
            "here".to_string()
        }
        "text" => {
            let entity = world.spawn_entity(EntityType::TextDisplay, TEXT_AT).await;
            let text = entity.as_text_display().ok_or("as_text_display: None")?;
            text.set_plain_text("one");
            describe(&entity).await
        }
        "retext" => {
            let entity = one(&world, EntityType::TextDisplay)?;
            let text = entity.as_text_display().ok_or("as_text_display: None")?;
            text.set_text(TextComponent::text("two\nlines"));
            describe(&entity).await
        }
        "style" => {
            let entity = one(&world, EntityType::TextDisplay)?;
            let text = entity.as_text_display().ok_or("as_text_display: None")?;
            text.set_background(0x80ff_0000_u32.cast_signed());
            text.set_line_width(400);
            let display = text.get_display();
            display.set_billboard(BillboardMode::Center);
            display.set_transformation(TransformationBuilder::new().uniform_scale(2.0).build());
            "styled".to_string()
        }
        "item" => {
            let entity = world.spawn_entity(EntityType::ItemDisplay, ITEM_AT).await;
            let item = entity.as_item_display().ok_or("as_item_display: None")?;
            item.set_item(Some(ItemStack::new("diamond", 1))).await;
            describe(&entity).await
        }
        "noitem" => {
            let entity = one(&world, EntityType::ItemDisplay)?;
            entity.as_item_display().ok_or("as_item_display: None")?.set_item(None).await;
            describe(&entity).await
        }
        "mode" => {
            let entity = one(&world, EntityType::ItemDisplay)?;
            let item = entity.as_item_display().ok_or("as_item_display: None")?;
            item.set_item_display_mode(ItemDisplayMode::Ground);
            format!("{:?}", item.get_item_display_mode())
        }
        "block" => {
            let entity = world.spawn_entity(EntityType::BlockDisplay, BLOCK_AT).await;
            let block = entity.as_block_display().ok_or("as_block_display: None")?;
            let gold = get_block_by_name("gold_block").ok_or("no gold block")?;
            let state = get_default_state_from_block_id(gold.id).ok_or("no state")?;
            block.set_block_state_id(state.id);
            describe(&entity).await
        }
        // The mistake: the id of the block instead of the id of its state
        "blockid" => {
            let entity = one(&world, EntityType::BlockDisplay)?;
            let gold = get_block_by_name("gold_block").ok_or("no gold block")?;
            entity.as_block_display().ok_or("as_block_display: None")?.set_block_state_id(gold.id);
            describe(&entity).await
        }
        "spin" => {
            let entity = one(&world, EntityType::ItemDisplay)?;
            let display = entity.as_display().ok_or("as_display: None")?;
            display.set_interpolation_start(0);
            display.set_interpolation_duration(20);
            let half = std::f32::consts::FRAC_1_SQRT_2;
            display.set_transformation(TransformationBuilder::new().left_rotation(0.0, half, 0.0, half).translation(0.0, 1.0, 0.0).build());
            "turned".to_string()
        }
        "glide" => {
            let entity = one(&world, EntityType::ItemDisplay)?;
            entity.as_display().ok_or("as_display: None")?.set_teleport_duration(20);
            "smooth".to_string()
        }
        "move" => {
            let entity = one(&world, EntityType::ItemDisplay)?;
            entity.teleport((5.5, 202.0, 3.5), player.get_world()).await;
            describe(&entity).await
        }
        "box" => {
            let entity = world.spawn_entity(EntityType::Interaction, BOX_AT).await;
            describe(&entity).await
        }
        "widen" => {
            let entity = one(&world, EntityType::Interaction)?;
            let target = entity.as_interaction().ok_or("as_interaction: None")?;
            target.set_width(1.5);
            target.set_height(2.0);
            target.set_response(true);
            describe(&entity).await
        }
        "stand" => {
            let entity = world.spawn_entity(EntityType::ArmorStand, TEXT_AT).await;
            entity.set_invisible(true);
            describe(&entity).await
        }
        "name" => {
            let entity = one(&world, EntityType::TextDisplay)?;
            entity.set_custom_name(TextComponent::text("a name"));
            entity.set_custom_name_visible(true);
            "named".to_string()
        }
        "tag" => {
            let mut count = 0;
            for entity in here(&world).iter().filter(|entity| !entity.is_living()) {
                entity.set_string(NAMESPACE, "tag", "mine").await;
                count += 1;
            }
            format!("tagged {count}")
        }
        "find" => {
            let mut found = Vec::new();
            for entity in here(&world) {
                if entity.get_type() != EntityType::Player {
                    found.push(describe(&entity).await);
                }
            }
            found.sort();
            format!("{} [{}]", found.len(), found.join(" | "))
        }
        "clicked" => {
            let entity = describe(&one(&world, EntityType::Interaction)?).await;
            format!("{entity} events={}", crate::CLICKS.load(Ordering::Relaxed))
        }
        "remove" => {
            one(&world, EntityType::TextDisplay)?.remove();
            "removed".to_string()
        }
        "clear" => {
            let all = here(&world);
            let mut count = 0;
            for entity in all.iter().filter(|entity| entity.get_type() != EntityType::Player) {
                entity.remove();
                count += 1;
            }
            format!("removed {count}")
        }
        "mount" => {
            let entity = one(&world, EntityType::TextDisplay)?;
            player.as_entity().add_passenger(entity).await;
            format!("passengers {}", player.as_entity().get_passengers().len())
        }
        other => return Err(format!("unknown word {other}")),
    };
    Ok(done)
}
