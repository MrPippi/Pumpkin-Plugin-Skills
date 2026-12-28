//! What the client sees of the mobs around it, and clicking and hitting them.

use azalea::{
    EntityRef, Vec3,
    core::entity_id::MinecraftEntityId,
    ecs::prelude::{With, Without},
    entity::{
        EntityKindComponent, LocalEntity, Position,
        metadata::{AbstractAgeableBaby, CurrentlyGlowing, CustomName, Health, IsPowered, SheepSheared, AbstractCubeMobSize, VillagerVillagerData, ZombieBaby},
    },
    prelude::*,
    registry::builtin::EntityKind,
};

use crate::{
    scenarios::say,
    steps::{Outcome, fail},
};

/// Only mobs this near are printed: the world has its own further away.
const NEAR: f64 = 20.0;
const STEP_TICKS: usize = 10;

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
    Ok(line)
}

/// As `chat`; besides that `!see` prints the mobs near the player, `!click` right-clicks the
/// nearest one and `!hit` hits it.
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
        let Some(nearest) = near.iter().find(|entity| entity.component::<EntityKindComponent>().is_ok_and(|kind| **kind != EntityKind::Item)) else {
            return fail(format!("no mob near the player to {action}"));
        };
        match action {
            "click" => bot.entity_interact(nearest.id()),
            "hit" => bot.attack(nearest.id()),
            other => return fail(format!("unknown action !{other}")),
        }
        bot.wait_ticks(STEP_TICKS).await;
    }
    Ok(())
}
