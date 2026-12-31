//! What the client sees of the mobs around it, and clicking and hitting them.

use azalea::{
    EntityRef, Vec3,
    core::{delta::LpVec3, entity_id::MinecraftEntityId},
    ecs::prelude::{With, Without},
    entity::{
        EntityKindComponent, LocalEntity, Position,
        metadata::{
            AbstractAgeableBaby, AbstractCubeMobSize, BackgroundColor, BillboardRenderConstraints, BlockDisplayBlockState, CurrentlyGlowing, CustomName, Health,
            InteractionHeight, InteractionWidth, IsPowered, ItemDisplayItemStack, LeftRotation, PosRotInterpolationDuration, Scale, SheepSheared, Text,
            TransformationInterpolationDuration, Translation, VillagerVillagerData, ZombieBaby,
        },
    },
    prelude::*,
    protocol::packets::game::s_interact::{InteractionHand, ServerboundInteract},
    registry::builtin::{BlockKind, EntityKind},
};

use crate::{
    scenarios::say,
    steps::{Outcome, fail},
};

/// Only mobs this near are printed: the world has its own further away.
const NEAR: f64 = 20.0;
const STEP_TICKS: usize = 10;
/// Aimed this far above the feet, in blocks.
const THROW_HEIGHT: f64 = 1.2;

fn position(entity: &EntityRef) -> Outcome<Vec3> {
    Ok(**entity.component::<Position>()?)
}

fn near(bot: &Client) -> Outcome<Vec<EntityRef>> {
    let own = bot.position()?;
    let mut found = Vec::new();
    for entity in bot.nearest_entities::<(With<MinecraftEntityId>, Without<LocalEntity>)>()? {
        if position(&entity)?.distance_to(own) <= NEAR {
            found.push(entity);
        }
    }
    Ok(found)
}

/// `CLIENT SEES <kind> at <x> <y> <z> health <h> [name=..] [glowing] [baby] [sheared] [powered] [size=..]`
fn describe(entity: &EntityRef) -> Outcome<String> {
    let at = position(entity)?;
    let mut line = format!("{:?} at {:.1} {:.1} {:.1}", **entity.component::<EntityKindComponent>()?, at.x, at.y, at.z);
    if let Ok(health) = entity.component::<Health>() {
        line += &format!(" health {:.1}", health.0);
    }
    if let Ok(name) = entity.component::<CustomName>() {
        if let Some(name) = &name.0 {
            line += &format!(" name={name}");
        }
    }
    let marks = [
        ("glowing", entity.component::<CurrentlyGlowing>().is_ok_and(|on| on.0)),
        ("baby", entity.component::<AbstractAgeableBaby>().is_ok_and(|on| on.0) || entity.component::<ZombieBaby>().is_ok_and(|on| on.0)),
        ("sheared", entity.component::<SheepSheared>().is_ok_and(|on| on.0)),
        ("powered", entity.component::<IsPowered>().is_ok_and(|on| on.0)),
    ];
    for (name, _) in marks.iter().filter(|(_, on)| *on) {
        line += &format!(" {name}");
    }
    if let Ok(size) = entity.component::<AbstractCubeMobSize>() {
        line += &format!(" size={}", size.0);
    }
    if let Ok(data) = entity.component::<VillagerVillagerData>() {
        line += &format!(" {:?} level {}", data.0.profession, data.0.level);
    }
    describe_display(entity, &mut line);
    Ok(line)
}

/// Sends what the vanilla client sends for a right click, read from its code (26.4.1): a packet for the
/// main hand, and one for the off hand unless the entity took the first. An `Interaction` entity and
/// a villager take it, an animal does not take an empty hand. A saddled pig or food in the hand would
/// also count as taken, which is not imitated. `Client::entity_interact` of azalea sends
/// two packets for the main hand instead, which no player does.
fn right_click(bot: &Client, entity: &EntityRef) -> Outcome<()> {
    let entity_id = *entity.component::<MinecraftEntityId>()?;
    let takes_it = matches!(**entity.component::<EntityKindComponent>()?, EntityKind::Interaction | EntityKind::Villager);
    let hands: &[InteractionHand] = if takes_it { &[InteractionHand::MainHand] } else { &[InteractionHand::MainHand, InteractionHand::OffHand] };
    for hand in hands {
        bot.write_packet(ServerboundInteract {
            entity_id,
            hand: *hand,
            location: LpVec3::from(Vec3 { x: 0.0, y: 0.5, z: 0.0 }),
            using_secondary_action: false,
        });
    }
    Ok(())
}

/// What a display or interaction entity shows: `text="..." background=<argb> shows <block or item>
/// billboard=<n> scale .. moved .. turned .. over <ticks> glides <ticks> box <width>x<height>`.
fn describe_display(entity: &EntityRef, line: &mut String) {
    if let Ok(text) = entity.component::<Text>() {
        *line += &format!(" text={:?}", text.0.to_string());
    }
    if let Ok(background) = entity.component::<BackgroundColor>() {
        *line += &format!(" background={:08x}", background.0);
    }
    if let Ok(block) = entity.component::<BlockDisplayBlockState>() {
        *line += &format!(" shows {:?}", BlockKind::from(block.0));
    }
    if let Ok(item) = entity.component::<ItemDisplayItemStack>() {
        *line += &format!(" shows {:?} x{}", item.0.kind(), item.0.count());
    }
    if let (Ok(billboard), Ok(scale), Ok(moved), Ok(turned), Ok(over), Ok(glide)) = (
        entity.component::<BillboardRenderConstraints>(),
        entity.component::<Scale>(),
        entity.component::<Translation>(),
        entity.component::<LeftRotation>(),
        entity.component::<TransformationInterpolationDuration>(),
        entity.component::<PosRotInterpolationDuration>(),
    ) {
        *line += &format!(
            " billboard={} scale {:.1} {:.1} {:.1} moved {:.1} {:.1} {:.1} turned {:.2} {:.2} {:.2} {:.2} over {} glides {}",
            billboard.0, scale.0.x, scale.0.y, scale.0.z, moved.0.x, moved.0.y, moved.0.z, turned.0.x, turned.0.y, turned.0.z, turned.0.w, over.0, glide.0
        );
    }
    if let (Ok(width), Ok(height)) = (entity.component::<InteractionWidth>(), entity.component::<InteractionHeight>()) {
        *line += &format!(" box {:.1}x{:.1}", width.0, height.0);
    }
}

/// As `chat`; besides that `!see` prints the mobs near the player, `!click` right-clicks the
/// nearest one, `!hit` hits it and `!throw` throws the held item at it; with a kind, as in
/// `!click Pig`, they take the nearest of that kind.
pub async fn mobs(bot: &Client, lines: &[String]) -> Outcome<()> {
    for line in lines {
        let Some(action) = line.strip_prefix('!') else {
            say(bot, std::slice::from_ref(line)).await?;
            continue;
        };
        let near = near(bot)?;
        if action == "see" {
            println!("CLIENT SEES {} mob(s)", near.len());
            for entity in &near {
                println!("CLIENT SEES {}", describe(entity)?);
            }
            continue;
        }
        // `!click Interaction` takes the nearest one of that kind
        let (action, wanted) = action.split_once(' ').map_or((action, None), |(action, kind)| (action, Some(kind)));
        let matches = |kind: EntityKind| wanted.map_or(kind != EntityKind::Item, |wanted| format!("{kind:?}") == wanted);
        let Some(nearest) = near.iter().find(|entity| entity.component::<EntityKindComponent>().is_ok_and(|kind| matches(**kind))) else {
            return fail(format!("no mob near the player to {action}"));
        };
        match action {
            "click" => right_click(bot, nearest)?,
            "hit" => bot.attack(nearest.id()),
            // Uses the held item in its direction: a snowball flies there
            "throw" => {
                let at = position(nearest)?;
                bot.look_at(Vec3 { y: at.y + THROW_HEIGHT, ..at });
                bot.wait_ticks(1).await;
                bot.start_use_item();
            }
            other => return fail(format!("unknown action !{other}")),
        }
        bot.wait_ticks(STEP_TICKS).await;
    }
    Ok(())
}
