//! One API call per action; the answer goes to the sender's chat.

use std::{
    cell::Cell,
    sync::atomic::{AtomicU32, Ordering},
};

use crate::fx::{self, Fx};
use pumpkin_plugin_api::{
    DamageType, ItemStack, Player, Server, TeamSettingsBuilder, TextComponent, World,
    command::{CommandError, CommandSender, ConsumedArgs},
    commands::CommandHandler,
    host::{
        common::{BlockPos, NamedColor},
        scoreboard::{DisplaySlot, RenderType, Scoreboard},
        status_effect::{StatusEffectInstance, StatusEffectType},
        world::BlockFlags,
    },
};

const OVERWORLD: &str = "minecraft:overworld";
const NETHER: &str = "minecraft:the_nether";
const END: &str = "minecraft:the_end";
/// The permission of the menu template's shop, for `menu deny` and `menu restore`.
const SHOP_PERMISSION: &str = "my-menu:shop";
/// What `hand cursor` puts on the cursor.
const CURSOR_ITEM: &str = "emerald";
const CURSOR_COUNT: u8 = 10;
/// The effects of `effect <name>`, for `effect show`.
const OTHER_EFFECTS: [StatusEffectType; 5] = [
    StatusEffectType::NightVision,
    StatusEffectType::Strength,
    StatusEffectType::Poison,
    StatusEffectType::InstantDamage,
    StatusEffectType::InstantHealth,
];
const TEAM: &str = "probe_team";
const OBJECTIVE: &str = "probe_board";
/// Block under the feet of the destinations of `go nether` and `go overworld`.
const NETHER_FLOOR: BlockPos = BlockPos { x: 8, y: 70, z: 8 };
const OVERWORLD_FLOOR: BlockPos = BlockPos { x: 8, y: 150, z: 8 };
// Far from the centre of the End: near it the ender dragon throws the player off the platform.
const END_FLOOR: BlockPos = BlockPos { x: 1608, y: 100, z: 8 };
/// Half the side of a platform, and the air above it.
const RADIUS: i32 = 2;
const HEADROOM: i32 = 4;

/// Counts `board count` calls, to see which storage lasts from one call to the next.
static IN_STATIC: AtomicU32 = AtomicU32::new(0);
thread_local!(static IN_THREAD_LOCAL: Cell<u32> = const { Cell::new(0) });

#[derive(Clone, Copy)]
pub enum Act {
    EffectAdd,
    EffectRemove,
    EffectHas,
    /// Type, amplifier, duration in ticks
    EffectGive(StatusEffectType, u8, u32),
    EffectTake(StatusEffectType),
    EffectShow,
    DenyShop,
    RestoreShop,
    CursorGive,
    CursorShow,
    OffHand,
    GoEnd,
    Fly(bool),
    AllowFlight(bool),
    Abilities,
    TeamCreate,
    TeamJoin,
    TeamUpdate,
    TeamLeave,
    TeamRemove,
    TeamShow,
    TabHeader,
    TabName(bool),
    GoNether,
    GoOverworld,
    GoWall,
    Where,
    Damage,
    Heal,
    Overheal,
    Food,
    Level,
    Vitals,
    BoardCreate,
    BoardDuplicate,
    BoardMissing,
    BoardSlots,
    BoardSidebar,
    BoardShow,
    Count,
    Fx(Fx),
}

fn failed(message: &str) -> CommandError {
    CommandError::CommandFailed(TextComponent::text(message))
}

fn place(player: &Player) -> String {
    let (x, y, z) = player.get_position();
    format!("world={} at {x:.1} {y:.1} {z:.1}", player.get_world().get_dimension())
}

/// Builds a stone floor with air above it, `solid` layers of stone instead of air at the bottom.
/// Returns what the server then has under the feet and at the feet.
async fn platform(world: &World, floor: BlockPos, solid: i32) -> String {
    let flags = BlockFlags::NOTIFY_LISTENERS;
    // Without this, blocks set in a chunk nobody is near are lost and the player arrives in whatever
    // was generated there. The platform stays inside one chunk.
    world.load_chunk(floor.x >> 4, floor.z >> 4, true).await;
    for dx in -RADIUS..=RADIUS {
        for dz in -RADIUS..=RADIUS {
            for dy in 0..=HEADROOM {
                let block = if dy <= solid { "stone" } else { "air" };
                let pos = BlockPos { x: floor.x + dx, y: floor.y + dy, z: floor.z + dz };
                world.set_block_by_name(pos, block.to_string(), flags).await;
            }
        }
    }
    let feet = BlockPos { y: floor.y + 1, ..floor };
    format!("floor={} feet={}", world.get_block(floor).name, world.get_block(feet).name)
}

async fn travel(player: Player, server: &Server, dimension: &str, floor: BlockPos, solid: i32) -> Result<String, CommandError> {
    let Some(world) = server.get_world_by_name(dimension) else {
        return Err(failed("no such world"));
    };
    let built = platform(&world, floor, solid).await;
    let target = (f64::from(floor.x) + 0.5, f64::from(floor.y + 1), f64::from(floor.z) + 0.5);
    player.teleport(target, None, None, world).await;
    // Read at once, in the same handler, to see whether it is already true
    Ok(format!("built {built}; right after the call {}", place(&player)))
}

fn scoreboard(server: &Server) -> Result<Scoreboard, CommandError> {
    let world = server.get_world_by_name(OVERWORLD).ok_or_else(|| failed("no overworld"))?;
    Ok(world.get_scoreboard())
}

fn team(prefix: &str, color: NamedColor) -> pumpkin_plugin_api::TeamSettings {
    TeamSettingsBuilder::new()
        .display_name(TextComponent::text("Probe team"))
        .prefix(TextComponent::text(prefix))
        .color(color)
        .build()
}

fn team_report(server: &Server, player: &Player) -> Result<String, CommandError> {
    let board = scoreboard(server)?;
    Ok(format!(
        "teams={:?} exists={} members={:?} of player={:?}",
        board.get_teams(),
        board.get_team(TEAM).is_some(),
        board.get_team_players(TEAM),
        player.get_team()
    ))
}

fn instance(effect_type: StatusEffectType, amplifier: u8, duration: u32) -> StatusEffectInstance {
    StatusEffectInstance { effect_type, duration, amplifier, ambient: false, show_particles: true, show_icon: true }
}

async fn describe(stack: Option<ItemStack>) -> String {
    match stack {
        Some(stack) => format!("{} x{}", stack.get_registry_key().await, stack.get_count().await),
        None => "nothing".to_string(),
    }
}

async fn answer(act: Act, player: Player, server: &Server) -> Result<String, CommandError> {
    let name = player.get_name();
    Ok(match act {
        Act::EffectAdd => {
            let effect = StatusEffectInstance {
                effect_type: StatusEffectType::Speed,
                duration: 2400,
                amplifier: 1,
                ambient: false,
                show_particles: true,
                show_icon: true,
            };
            player.add_effect(effect).await;
            format!("effect added, has={}", player.has_effect(StatusEffectType::Speed))
        }
        Act::EffectRemove => {
            player.remove_effect(StatusEffectType::Speed);
            format!("effect removed, has={}", player.has_effect(StatusEffectType::Speed))
        }
        Act::EffectHas => format!("has={}", player.has_effect(StatusEffectType::Speed)),
        Act::EffectGive(effect, amplifier, duration) => {
            player.add_effect(instance(effect, amplifier, duration)).await;
            format!("{effect:?} added, has={}", player.has_effect(effect))
        }
        Act::EffectTake(effect) => {
            player.remove_effect(effect);
            format!("{effect:?} removed, has={}", player.has_effect(effect))
        }
        Act::EffectShow => {
            let held: Vec<String> = OTHER_EFFECTS.iter().filter(|effect| player.has_effect(**effect)).map(|effect| format!("{effect:?}")).collect();
            format!("effects [{}] health={}", held.join(" "), player.get_health())
        }
        Act::DenyShop => {
            player.set_permission(SHOP_PERMISSION, false);
            format!("has {SHOP_PERMISSION}={}", player.has_permission(SHOP_PERMISSION.to_string()).await)
        }
        Act::RestoreShop => {
            player.unset_permission(SHOP_PERMISSION);
            format!("has {SHOP_PERMISSION}={}", player.has_permission(SHOP_PERMISSION.to_string()).await)
        }
        Act::CursorGive => {
            let inventory = player.get_inventory();
            inventory.set_cursor_item(Some(ItemStack::new(CURSOR_ITEM, CURSOR_COUNT))).await;
            inventory.sync();
            format!("cursor={}", describe(inventory.get_cursor_item()).await)
        }
        Act::CursorShow => format!("cursor={}", describe(player.get_inventory().get_cursor_item()).await),
        Act::OffHand => format!("off hand={}", describe(player.get_inventory().get_off_hand()).await),
        Act::GoEnd => travel(player, server, END, END_FLOOR, 0).await?,
        Act::Fly(on) => {
            player.set_flying(on);
            format!("set_flying({on}), is_flying={}", player.is_flying())
        }
        Act::AllowFlight(on) => {
            player.set_allow_flight(on);
            format!("set_allow_flight({on}), allow_flying={}", player.get_abilities().allow_flying)
        }
        Act::Abilities => {
            let abilities = player.get_abilities();
            format!("abilities flying={} allow_flying={}", abilities.flying, abilities.allow_flying)
        }
        Act::TeamCreate => {
            scoreboard(server)?.create_team(TEAM, team("[P] ", NamedColor::Red));
            team_report(server, &player)?
        }
        Act::TeamJoin => {
            scoreboard(server)?.add_player_to_team(TEAM, &name);
            team_report(server, &player)?
        }
        Act::TeamUpdate => {
            scoreboard(server)?.update_team(TEAM, team("[Q] ", NamedColor::Blue));
            team_report(server, &player)?
        }
        Act::TeamLeave => {
            scoreboard(server)?.remove_player_from_team(TEAM, &name);
            team_report(server, &player)?
        }
        Act::TeamRemove => {
            scoreboard(server)?.remove_team(TEAM);
            team_report(server, &player)?
        }
        Act::TeamShow => team_report(server, &player)?,
        Act::TabHeader => {
            player.set_tab_list_header_footer(TextComponent::text("probe header"), TextComponent::text("probe footer"));
            "tab header set".to_string()
        }
        Act::TabName(on) => {
            player.set_tab_list_name(on.then(|| TextComponent::text("Probe the Great")));
            format!("tab name set: {on}")
        }
        Act::GoNether => travel(player, server, NETHER, NETHER_FLOOR, 0).await?,
        Act::GoOverworld => travel(player, server, OVERWORLD, OVERWORLD_FLOOR, 0).await?,
        // Stone where the feet and the head will be: does the server move the player there?
        Act::GoWall => travel(player, server, OVERWORLD, OVERWORLD_FLOOR, 2).await?,
        Act::Where => format!("now {}", place(&player)),
        Act::Damage => {
            player.damage(8.0, DamageType::Generic).await;
            format!("damage(8) health={}", player.get_health())
        }
        Act::Heal => {
            player.heal(3.0).await;
            format!("heal(3) health={}", player.get_health())
        }
        Act::Overheal => {
            player.set_health(100.0);
            format!("set_health(100) health={}", player.get_health())
        }
        Act::Food => {
            player.set_food_level(7).await;
            format!("set_food_level(7) food={} saturation={}", player.get_food_level(), player.get_saturation())
        }
        Act::Level => {
            player.set_experience_level(9).await;
            format!("set_experience_level(9) level={}", player.get_experience_level())
        }
        Act::Vitals => format!("health={} food={}", player.get_health(), player.get_food_level()),
        Act::BoardCreate => {
            let board = scoreboard(server)?;
            board.add_objective(OBJECTIVE, TextComponent::text("First"), RenderType::Integer, None);
            board.update_score(&name, OBJECTIVE, 3, None);
            format!("board has={} score={:?}", board.has_objective(OBJECTIVE), board.get_score(&name, OBJECTIVE))
        }
        Act::BoardDuplicate => {
            let board = scoreboard(server)?;
            board.add_objective(OBJECTIVE, TextComponent::text("Second"), RenderType::Integer, None);
            format!("duplicate add, score={:?}", board.get_score(&name, OBJECTIVE))
        }
        Act::BoardMissing => {
            let board = scoreboard(server)?;
            let returned = board.add_score(&name, "probe_missing", 4);
            format!("add_score on missing returned {returned}, get_score={:?}", board.get_score(&name, "probe_missing"))
        }
        Act::BoardSlots => {
            let board = scoreboard(server)?;
            board.set_display_slot(DisplaySlot::PlayerList, OBJECTIVE);
            board.set_display_slot(DisplaySlot::BelowName, OBJECTIVE);
            "slots set".to_string()
        }
        Act::BoardSidebar => {
            let board = scoreboard(server)?;
            board.set_display_slot(DisplaySlot::Sidebar, OBJECTIVE);
            "sidebar set".to_string()
        }
        Act::BoardShow => {
            let board = scoreboard(server)?;
            format!("board has={} score={:?}", board.has_objective(OBJECTIVE), board.get_score(&name, OBJECTIVE))
        }
        Act::Fx(fx) => fx::run(fx, &player, server),
        Act::Count => {
            let in_static = IN_STATIC.fetch_add(1, Ordering::Relaxed) + 1;
            let in_thread_local = IN_THREAD_LOCAL.with(|count| {
                count.set(count.get() + 1);
                count.get()
            });
            format!("count static={in_static} thread_local={in_thread_local}")
        }
    })
}

impl CommandHandler for Act {
    async fn handle(&self, sender: CommandSender, server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let Some(player) = sender.as_player() else {
            return Err(failed("Only a player can be probed."));
        };
        let text = answer(*self, player, &server).await?;
        sender.send_message(TextComponent::text(&format!("probe: {text}")));
        Ok(1)
    }
}
