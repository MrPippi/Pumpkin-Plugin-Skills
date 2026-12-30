//! What each word after `/world` does. `room` is the world the probe makes.

use pumpkin_plugin_api::{
    GameRule, Player, Server, World,
    host::{
        common::BlockPos,
        server::Dimension,
        world::{BlockFlags, WorldSpawnLocation},
    },
    persistent_data::PersistentDataHolder,
};

pub const WORDS: &[&str] = &[
    "make", "again", "nether", "escape", "empty", "list", "names", "floor", "enter", "enterslow", "leave", "where", "drop", "rush", "dropmain",
    "dropnone", "rules", "readrules", "noon", "clock", "stopclock", "rain", "border", "shrink", "forced", "readborder", "outside", "spawnpoint", "readspawn",
    "gold", "readgold", "health", "remember", "ground", "holes", "stone",
];

const ROOM: &str = "room";
const MAIN: &str = "minecraft:overworld";
const FLOOR_Y: i32 = 199;
const RADIUS: i32 = 12;
const EVENT_FLOOR_Y: i32 = 120;
const EVENT_RADIUS: i32 = 10;

fn room(server: &Server) -> Result<World, String> {
    server.get_world_by_name(ROOM).ok_or_else(|| "there is no room".to_string())
}

fn main_world(server: &Server) -> Result<World, String> {
    server.get_world_by_name(MAIN).ok_or_else(|| "there is no main world".to_string())
}

fn describe(world: &World) -> String {
    format!("{} {} seed {}", world.get_name(), world.get_dimension(), world.get_seed())
}

fn place(player: &Player) -> String {
    let (x, y, z) = player.get_position();
    format!("{} {} at {x:.1} {y:.1} {z:.1}", player.get_world().get_name(), player.get_world().get_dimension())
}

/// A stone floor around x 0, z 0, in a world where nobody is.
async fn floor(world: &World) -> usize {
    let mut loaded = 0;
    for chunk in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
        // Without this the chunk may be unloaded again before the floor is done
        world.set_chunk_force_loaded(chunk.0, chunk.1, true);
        loaded += usize::from(world.load_chunk(chunk.0, chunk.1, true).await.is_some());
    }
    for x in -RADIUS..=RADIUS {
        for z in -RADIUS..=RADIUS {
            world.set_block_by_name(BlockPos { x, y: FLOOR_Y, z }, "stone".to_string(), BlockFlags::NOTIFY_LISTENERS).await;
        }
    }
    loaded
}

const GOLD: BlockPos = BlockPos { x: 5, y: FLOOR_Y, z: 5 };
const ABOVE: (f64, f64, f64) = (0.5, 200.0, 0.5);

pub async fn act(word: &str, player: Option<Player>, server: Server) -> Result<String, String> {
    let someone = || player.as_ref().ok_or_else(|| "only a player".to_string());
    let done = match word {
        "make" => describe(&server.create_world_with_seed(ROOM.to_string(), Dimension::Overworld, Some(42)).await),
        "again" => describe(&server.create_world_with_seed(ROOM.to_string(), Dimension::Overworld, Some(7)).await),
        "nether" => describe(&server.create_world(ROOM.to_string(), Dimension::Nether).await),
        "escape" => describe(&server.create_world("../outside".to_string(), Dimension::Overworld).await),
        "empty" => describe(&server.create_world(String::new(), Dimension::Overworld).await),
        "list" => {
            let mut names: Vec<String> = server.get_all_worlds().iter().map(describe).collect();
            names.sort();
            names.join(" | ")
        }
        "names" => {
            let mut found = Vec::new();
            for name in [ROOM, MAIN, "minecraft:the_nether", "world", "Room", "nowhere"] {
                found.push(format!("{name}={}", server.get_world_by_name(name).map_or("none".to_string(), |world| describe(&world))));
            }
            found.join(" | ")
        }
        "floor" => format!("{} chunks", floor(&room(&server)?).await),
        "enter" => {
            let player = someone()?;
            player.teleport(ABOVE, None, None, room(&server)?).await;
            format!("after the call {}", place(player))
        }
        "enterslow" => {
            let player = someone()?;
            player.teleport_world(room(&server)?, ABOVE, None, None).await;
            format!("after the call {}", place(player))
        }
        "leave" => {
            let player = someone()?;
            let world = main_world(&server)?;
            let spawn = world.get_spawn_location().pos;
            player.teleport_world(world, (f64::from(spawn.x) + 0.5, f64::from(spawn.y), f64::from(spawn.z) + 0.5), None, None).await;
            format!("after the call {}", place(player))
        }
        "where" => place(someone()?),
        "drop" => format!("{:?} loaded={}", server.unload_world(ROOM.to_string()).await, server.has_world(ROOM)),
        // `teleport` out and unload in one go: the player has not left yet
        "rush" => {
            let player = someone()?;
            player.teleport((0.5, 71.0, 0.5), None, None, main_world(&server)?).await;
            format!("{:?}", server.unload_world(ROOM.to_string()).await)
        }
        "dropmain" => format!("{:?}", server.unload_world(MAIN.to_string()).await),
        "dropnone" => format!("{:?}", server.unload_world("nowhere".to_string()).await),
        "rules" => {
            let room = room(&server)?;
            room.set_game_rule_bool(GameRule::KeepInventory, true);
            room.set_game_rule_bool(GameRule::SpawnMobs, false);
            room.set_game_rule_int(GameRule::RandomTickSpeed, 0);
            "set".to_string()
        }
        "readrules" => {
            let read = |world: &World| {
                format!(
                    "keep {:?} mobs {:?} ticks {:?}",
                    world.get_game_rule_bool(GameRule::KeepInventory),
                    world.get_game_rule_bool(GameRule::SpawnMobs),
                    world.get_game_rule_int(GameRule::RandomTickSpeed)
                )
            };
            format!("room {} main {}", read(&room(&server)?), read(&main_world(&server)?))
        }
        "noon" => {
            room(&server)?.set_time_of_day(6000);
            "set".to_string()
        }
        "clock" => format!("room {} main {}", room(&server)?.get_time_of_day(), main_world(&server)?.get_time_of_day()),
        "stopclock" => {
            room(&server)?.set_game_rule_bool(GameRule::AdvanceTime, false);
            "set".to_string()
        }
        "rain" => {
            let room = room(&server)?;
            room.set_raining(true).await;
            format!("room {} main {}", room.is_raining(), main_world(&server)?.is_raining())
        }
        "border" => {
            let border = room(&server)?.get_world_border();
            border.set_center(0.0, 0.0);
            border.set_diameter(20.0, None);
            "set".to_string()
        }
        "shrink" => {
            room(&server)?.get_world_border().set_diameter(10.0, Some(2000));
            "set".to_string()
        }
        "readborder" => {
            let read = |world: &World| {
                let border = world.get_world_border();
                format!("{} damage {} buffer {}", border.get_diameter(), border.get_damage_amount(), border.get_damage_buffer())
            };
            format!("room {} main {}", read(&room(&server)?), read(&main_world(&server)?))
        }
        "forced" => {
            let mut forced = room(&server)?.get_force_loaded_chunks();
            forced.sort_unstable();
            format!("{forced:?}")
        }
        "outside" => {
            let player = someone()?;
            let border = room(&server)?.get_world_border();
            border.set_damage_amount(1.0);
            border.set_damage_buffer(0.0);
            player.teleport((11.8, 200.0, 0.5), None, None, room(&server)?).await;
            format!("contains {}", border.contains(11.8, 0.5))
        }
        "spawnpoint" => {
            room(&server)?.set_spawn_location(WorldSpawnLocation { pos: BlockPos { x: 3, y: 200, z: 3 }, yaw: 90.0, pitch: 0.0 });
            "set".to_string()
        }
        "readspawn" => {
            let read = |world: &World| {
                let spawn = world.get_spawn_location();
                format!("{} {} {} yaw {}", spawn.pos.x, spawn.pos.y, spawn.pos.z, spawn.yaw)
            };
            format!("room {} main {}", read(&room(&server)?), read(&main_world(&server)?))
        }
        "gold" => {
            let set = room(&server)?.set_block_by_name(GOLD, "gold_block".to_string(), BlockFlags::NOTIFY_LISTENERS).await;
            format!("placed {set}")
        }
        "readgold" => {
            let room = room(&server)?;
            room.load_chunk(0, 0, true).await;
            room.get_block(GOLD).name
        }
        // As if the player had entered the arena of the template from a world that is gone since
        "remember" => {
            let player = someone()?;
            for key in ["back_x", "back_y", "back_z"] {
                player.set_double("my-worlds", key, 1.5).await;
            }
            player.set_string("my-worlds", "back_world", "nowhere").await;
            "set".to_string()
        }
        "ground" => {
            let world = main_world(&server)?;
            let spawn = world.get_spawn_location().pos;
            world.load_chunk(spawn.x >> 4, spawn.z >> 4, true).await;
            format!("spawn y {} top block {}", spawn.y, world.get_top_block_y(spawn.x, spawn.z))
        }
        // How much of the floor of the template's arena is there
        "holes" => {
            let arena = server.get_world_by_name("my-worlds_arena").ok_or("no arena")?;
            let mut stone = 0;
            for x in -RADIUS..RADIUS {
                for z in -RADIUS..RADIUS {
                    stone += usize::from(arena.get_block(BlockPos { x, y: FLOOR_Y, z }).name == "stone");
                }
            }
            format!("{stone} of {}", (RADIUS * 2) * (RADIUS * 2))
        }
        // The platform of the evaluation task, in the world the player is in
        "stone" => {
            let world = someone()?.get_world();
            let mut stone = 0;
            for x in -EVENT_RADIUS..EVENT_RADIUS {
                for z in -EVENT_RADIUS..EVENT_RADIUS {
                    stone += usize::from(world.get_block(BlockPos { x, y: EVENT_FLOOR_Y, z }).name == "stone");
                }
            }
            format!("{stone} of {}", (EVENT_RADIUS * 2) * (EVENT_RADIUS * 2))
        }
        "health" => format!("{:.1}", someone()?.get_health()),
        other => return Err(format!("unknown word {other}")),
    };
    Ok(done)
}
