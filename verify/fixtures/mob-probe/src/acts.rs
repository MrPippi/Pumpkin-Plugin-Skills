//! What each word after `/mob` does. The mob is always the one spawned last.

use std::sync::{Mutex, atomic::Ordering};

use pumpkin_plugin_api::{
    DamageType, ItemStack, Player, TextComponent,
    ai::register_ai_goal,
    host::{
        attributes::Attribute,
        common::BlockPos,
        entity_types::EntityType,
        uuid::Uuid,
        world::{BlockFlags, BuiltinAiGoal, Entity, EquipmentSlot, LivingEntity, Mob, World},
    },
    mobs::{Ageable, Creeper, EntityCastExt, Sheep, Slime, Villager, VillagerProfession, Zombie, DyeColor},
    persistent_data::PersistentDataHolder,
};

use crate::goals::{ASKED, Errand, STARTS, STOPS, TICKS, WANTED};

const FLOOR_Y: i32 = 199;
const RADIUS: i32 = 12;
const HEADROOM: i32 = 4;
const NAMESPACE: &str = env!("CARGO_PKG_NAME");

static LAST: Mutex<Option<Uuid>> = Mutex::new(None);
/// Where the mob was at `/mob spot`.
static SPOT: Mutex<Option<(f64, f64, f64)>> = Mutex::new(None);

fn last(world: &World) -> Result<Entity, String> {
    let id = LAST.lock().map_err(|_| "poisoned")?.ok_or("nothing spawned yet")?;
    world.get_entity_by_uuid(id).ok_or_else(|| "get_entity_by_uuid: None".to_string())
}

fn mob(world: &World) -> Result<Mob, String> {
    last(world)?.as_mob().ok_or_else(|| "as_mob: None".to_string())
}

fn living(world: &World) -> Result<LivingEntity, String> {
    last(world)?.as_living().ok_or_else(|| "as_living: None".to_string())
}

/// A stone floor around x 0, z 0 high above the ground, and the player on it.
async fn floor(player: &Player, world: World) -> String {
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
    "floor built".to_string()
}

async fn spawn(world: &World, kind: EntityType, at: (f64, f64)) -> String {
    let entity = world.spawn_entity(kind, (at.0, f64::from(FLOOR_Y + 1), at.1)).await;
    if let Ok(mut last) = LAST.lock() {
        *last = Some(entity.get_uuid());
    }
    format!("spawned {:?} valid={} living={} mob={}", entity.get_type(), entity.is_valid(), entity.is_living(), entity.is_mob())
}

fn place(entity: &Entity) -> String {
    let (x, y, z) = entity.get_position();
    format!("{x:.1} {y:.1} {z:.1}")
}

/// The name of the entity with this id, for a target.
fn target_name(mob: &Mob) -> String {
    mob.get_target().map_or("nobody".to_string(), |target| format!("{:?}", target.get_type()))
}

pub async fn act(word: &str, player: Player) -> Result<String, String> {
    let world = player.get_world();
    let done = match word {
        "floor" => floor(&player, world).await,
        "cow" => spawn(&world, EntityType::Cow, (4.5, 0.5)).await,
        "sheep" => spawn(&world, EntityType::Sheep, (4.5, 0.5)).await,
        "zombie" => spawn(&world, EntityType::Zombie, (6.5, 0.5)).await,
        "husk" => spawn(&world, EntityType::Husk, (6.5, 0.5)).await,
        "villager" => spawn(&world, EntityType::Villager, (4.5, 0.5)).await,
        "creeper" => spawn(&world, EntityType::Creeper, (9.5, 0.5)).await,
        "slime" => spawn(&world, EntityType::Slime, (6.5, 0.5)).await,
        "golem" => spawn(&world, EntityType::IronGolem, (4.5, 0.5)).await,
        "stand" => spawn(&world, EntityType::ArmorStand, (4.5, 0.5)).await,
        "far" => {
            let entity = world.spawn_entity(EntityType::Cow, (5000.5, 200.0, 5000.5)).await;
            if let Ok(mut last) = LAST.lock() {
                *last = Some(entity.get_uuid());
            }
            format!("spawned far valid={}", entity.is_valid())
        }
        "where" => {
            let entity = last(&world)?;
            format!("at {} valid={} dead={}", place(&entity), entity.is_valid(), entity.is_dead())
        }
        // A mob may wander between two commands, so where it spawned says nothing about a later one
        "spot" => {
            let entity = last(&world)?;
            *SPOT.lock().map_err(|_| "poisoned")? = Some(entity.get_position());
            format!("spot {}", place(&entity))
        }
        "moved" => {
            let from = SPOT.lock().map_err(|_| "poisoned")?.ok_or("no spot yet")?;
            let at = last(&world)?.get_position();
            format!("moved {:.2}", (at.0 - from.0).hypot(at.1 - from.1).hypot(at.2 - from.2))
        }
        // The number changes when the mob is loaded again; the UUID does not
        "id" => {
            let entity = last(&world)?;
            format!("id {} at {}", entity.get_id(), place(&entity))
        }
        // Keeps the platform loaded when no player is there: the mobs stay the same entities
        "hold" => {
            for (x, z) in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
                world.set_chunk_force_loaded(x, z, true);
            }
            "platform held".to_string()
        }
        // The player steps out of the mob's way, off to where the mob is unloaded, and back
        "aside" => {
            player.teleport((0.5, f64::from(FLOOR_Y + 1), 9.5), None, None, world).await;
            "player aside".to_string()
        }
        // Two corners of the platform, some 30 blocks apart
        "corner" => {
            player.teleport((-10.5, f64::from(FLOOR_Y + 1), -10.5), None, None, world).await;
            "player in the corner".to_string()
        }
        "opposite" => {
            player.teleport((11.5, f64::from(FLOOR_Y + 1), 11.5), None, None, world).await;
            "player in the opposite corner".to_string()
        }
        "away" => {
            player.teleport((3000.5, 250.0, 3000.5), None, None, world).await;
            player.set_allow_flight(true);
            player.set_flying(true);
            "player away".to_string()
        }
        // Straight up: too far for a mob to stay, near enough for its chunk to stay loaded
        "up" => {
            player.teleport((0.5, f64::from(FLOOR_Y) + 140.0, 9.5), None, None, world).await;
            player.set_allow_flight(true);
            player.set_flying(true);
            "player up".to_string()
        }
        // Moves the mob to where the player can reach it
        "here" => {
            let entity = last(&world)?;
            entity.teleport((2.5, f64::from(FLOOR_Y + 1), 0.5), player.get_world()).await;
            format!("moved to {}", place(&entity))
        }
        "back" => {
            player.teleport((0.5, f64::from(FLOOR_Y + 1), 9.5), None, None, world).await;
            "player back".to_string()
        }
        "count" => {
            let near = world.get_entities_in_box((-12.0, 190.0, -12.0), (13.0, 210.0, 13.0));
            let kinds: Vec<String> = near.iter().map(|entity| format!("{:?}", entity.get_type())).collect();
            format!("in the box: {}", kinds.join(" "))
        }
        "remove" => {
            last(&world)?.remove();
            "removed".to_string()
        }

        "name" => {
            let entity = last(&world)?;
            entity.set_custom_name(TextComponent::text("Bessie"));
            entity.set_custom_name_visible(true);
            format!("named {:?} visible={}", entity.get_custom_name().map(|name| name.get_text()), entity.is_custom_name_visible())
        }
        "glow" => {
            let entity = last(&world)?;
            entity.set_glowing(true);
            format!("glowing={}", entity.is_glowing())
        }
        "shield" => {
            let entity = last(&world)?;
            entity.set_invulnerable(true);
            format!("invulnerable={}", entity.is_invulnerable())
        }
        "health" => {
            let living = living(&world)?;
            let before = (living.get_health(), living.get_max_health());
            living.set_max_health(40.0);
            living.set_health(40.0);
            format!("health {before:?} -> {:?}", (living.get_health(), living.get_max_health()))
        }
        "hurt" => {
            let living = living(&world)?;
            let before = living.get_health();
            living.damage(3.0, DamageType::Generic).await;
            format!("health {before} -> {} dead={}", living.get_health(), living.is_dead())
        }
        "kill" => {
            let living = living(&world)?;
            living.damage(1000.0, DamageType::Generic).await;
            format!("health {} dead={}", living.get_health(), living.is_dead())
        }
        "speed" => {
            let living = living(&world)?;
            let before = living.get_attribute_base(Attribute::MovementSpeed);
            living.set_attribute_base(Attribute::MovementSpeed, 0.5);
            format!("speed {before:.2} -> {:.2}", living.get_attribute_base(Attribute::MovementSpeed))
        }
        "scale" => {
            let living = living(&world)?;
            living.set_attribute_base(Attribute::Scale, 2.0);
            format!("scale {:.2}", living.get_attribute_value(Attribute::Scale))
        }
        "helmet" => {
            let living = living(&world)?;
            living.set_equipment(EquipmentSlot::Head, Some(ItemStack::new("minecraft:iron_helmet", 1))).await;
            let worn = match living.get_equipment(EquipmentSlot::Head) {
                Some(stack) => stack.get_registry_key().await,
                None => "nothing".to_string(),
            };
            format!("wears {worn}")
        }

        "freeze" => {
            let mob = mob(&world)?;
            mob.set_ai_disabled(true);
            format!("ai disabled={}", mob.is_ai_disabled())
        }
        "thaw" => {
            let mob = mob(&world)?;
            mob.set_ai_disabled(false);
            format!("ai disabled={}", mob.is_ai_disabled())
        }
        "clear" => {
            mob(&world)?.clear_ai_goals().await;
            "goals cleared".to_string()
        }
        "hunt" => {
            let mob = mob(&world)?;
            mob.add_ai_goal(1, BuiltinAiGoal::MeleeAttack(1.0));
            "melee attack added".to_string()
        }
        "wander" => {
            mob(&world)?.add_ai_goal(5, BuiltinAiGoal::WanderAround(1.0));
            "wander added".to_string()
        }
        "stare" => {
            mob(&world)?.add_ai_goal(5, BuiltinAiGoal::LookAtPlayer(16.0));
            "look at player added".to_string()
        }
        "flee" => {
            mob(&world)?.add_ai_goal(1, BuiltinAiGoal::AvoidEntity(16.0));
            "avoid entity added".to_string()
        }
        "zombiehunt" => {
            mob(&world)?.add_ai_goal(1, BuiltinAiGoal::ZombieAttack(1.0));
            "zombie attack added".to_string()
        }
        "target" => {
            let mob = mob(&world)?;
            mob.set_target(Some(player.as_entity()));
            format!("target {}", target_name(&mob))
        }
        "untarget" => {
            let mob = mob(&world)?;
            mob.set_target(None);
            format!("target {}", target_name(&mob))
        }
        "who" => format!("target {}", target_name(&mob(&world)?)),
        "goal" => {
            let id = register_ai_goal(Errand);
            mob(&world)?.add_custom_ai_goal(1, id);
            format!("custom goal {id} added")
        }
        "errand" => {
            WANTED.store(true, Ordering::Relaxed);
            "errand wanted".to_string()
        }
        "rest" => {
            WANTED.store(false, Ordering::Relaxed);
            "errand over".to_string()
        }
        "goals" => format!(
            "asked={} starts={} ticks={} stops={}",
            ASKED.load(Ordering::Relaxed) > 0,
            STARTS.load(Ordering::Relaxed),
            TICKS.load(Ordering::Relaxed) > 0,
            STOPS.load(Ordering::Relaxed)
        ),
        "walk" => {
            let mob = mob(&world)?;
            let goal = (-6.5, f64::from(FLOOR_Y + 1), 0.5);
            let reach = mob.can_reach(goal, 1.0);
            format!("can_reach={reach} navigate={} navigating={}", mob.navigate_to_pos(goal, 1.0), mob.is_navigating())
        }
        // Beyond the edge of the platform
        "stray" => {
            let mob = mob(&world)?;
            let goal = (30.5, f64::from(FLOOR_Y + 1), 0.5);
            format!("can_reach={} navigate={} navigating={}", mob.can_reach(goal, 1.0), mob.navigate_to_pos(goal, 1.0), mob.is_navigating())
        }
        "follow" => {
            let mob = mob(&world)?;
            format!("navigate={} navigating={}", mob.navigate_to_entity(player.as_entity(), 1.0), mob.is_navigating())
        }
        "walking" => {
            let mob = mob(&world)?;
            format!("navigating={} reached={}", mob.is_navigating(), mob.has_reached_destination())
        }
        "halt" => {
            let mob = mob(&world)?;
            mob.stop_navigation();
            format!("navigating={}", mob.is_navigating())
        }

        "pink" => {
            let entity = last(&world)?;
            let sheep = Sheep::from_entity(&entity).ok_or("not a sheep")?;
            sheep.set_color(DyeColor::Pink);
            sheep.set_sheared(true);
            format!("sheep {:?} sheared={}", sheep.get_color(), sheep.is_sheared())
        }
        "baby" => {
            let entity = last(&world)?;
            if let Some(zombie) = Zombie::from_entity(&entity) {
                zombie.set_baby(true);
                return Ok(format!("zombie baby={}", zombie.is_baby()));
            }
            let animal = entity.cast::<Ageable>().ok_or("neither zombie nor ageable")?;
            animal.set_baby(true);
            format!("animal baby={} age={}", animal.is_baby(), animal.get_age())
        }
        "smith" => {
            let entity = last(&world)?;
            let villager = Villager::from_entity(&entity).ok_or("not a villager")?;
            villager.set_profession(VillagerProfession::Weaponsmith);
            villager.set_level(3);
            format!("villager {:?} level {}", villager.get_profession(), villager.get_level())
        }
        "charge" => {
            let entity = last(&world)?;
            let creeper = Creeper::from_entity(&entity).ok_or("not a creeper")?;
            creeper.set_powered(true);
            format!("creeper powered={} fuse={}", creeper.is_powered(), creeper.get_fuse())
        }
        "big" => {
            let entity = last(&world)?;
            let slime = Slime::from_entity(&entity).ok_or("not a slime")?;
            slime.set_size(4);
            format!("slime size={}", slime.get_size())
        }

        "mark" => {
            let entity = last(&world)?;
            entity.set_int(NAMESPACE, "mark", 7).await;
            let tagged = entity.add_scoreboard_tag("mob-probe");
            format!("mark {:?} tagged={tagged}", entity.get_int(NAMESPACE, "mark").await)
        }
        // Finds marked mobs without knowing their UUID: works after a restart too
        "marked" => {
            let mut found = Vec::new();
            for entity in world.get_entities() {
                let mark = entity.get_int(NAMESPACE, "mark").await;
                let tagged = entity.has_scoreboard_tag("mob-probe");
                if mark.is_some() || tagged {
                    if let Ok(mut last) = LAST.lock() {
                        *last = Some(entity.get_uuid());
                    }
                    let name = entity.get_custom_name().map(|name| name.get_text());
                    let ai = entity.as_mob().map(|mob| mob.is_ai_disabled());
                    let health = entity.as_living().map(|living| living.get_health());
                    found.push(format!("{:?} mark={mark:?} tagged={tagged} name={name:?} ai_disabled={ai:?} health={health:?}", entity.get_type()));
                }
            }
            format!("marked {}: {}", found.len(), found.join("; "))
        }
        other => return Err(format!("no action {other}")),
    };
    Ok(done)
}

pub const WORDS: &[&str] = &[
    "floor", "cow", "sheep", "zombie", "husk", "villager", "creeper", "slime", "golem", "stand", "far", "where", "spot", "moved", "count", "remove",
    "name", "glow", "shield", "health", "hurt", "kill", "speed", "scale", "helmet", "freeze", "thaw", "clear", "hunt", "wander",
    "stare", "flee", "target", "untarget", "who", "goal", "errand", "rest", "goals", "walk", "follow", "walking", "halt", "pink",
    "baby", "smith", "charge", "big", "mark", "marked", "id", "hold", "aside", "corner", "opposite", "away", "up", "here", "back", "stray", "zombiehunt", "nospawn", "nodamage", "noclick", "clicks", "hands",
];
