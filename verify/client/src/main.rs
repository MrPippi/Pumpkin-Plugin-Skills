//! Test client for the runtime checks: joins an offline-mode test server and plays one scenario.
//!
//!   probe-client <host:port> <scenario> [chat line ...]
//!
//! The player is called `probe`, or what `PROBE_NAME` says: some scenarios need two players.
//! After the scenario started, every chat message the client receives is printed as `CLIENT CHAT ...`.
//!
//! Prints lines starting with `CLIENT`; exit code 0 means every step of the scenario held.
mod craft;
mod menu_ops;
mod mobs;
mod scenarios;
mod steps;

use std::{
    process::exit,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use azalea::{
    NoState,
    prelude::*,
    protocol::packets::game::{ClientboundGamePacket, c_boss_event::Operation, c_game_event::EventType as WorldEvent, c_set_objective::Method, c_set_player_team::Method as TeamMethod},
};

const WATCHDOG: Duration = Duration::from_secs(90);
/// `Event::Spawn` fires again after a reconnect; the scenario must run once.
static STARTED: AtomicBool = AtomicBool::new(false);
static SCENARIO: OnceLock<String> = OnceLock::new();
/// What the `chat` scenario sends, one line at a time.
static LINES: OnceLock<Vec<String>> = OnceLock::new();
/// How many entries at the end of the recipe book are printed: the recipes of plugins come last.
const RECIPES_SHOWN: usize = 4;
const PLAYER: &str = "probe";
/// The test script says this in chat once its setup commands were answered.
const READY_WORD: &str = "probe-ready";
static READY: AtomicBool = AtomicBool::new(false);

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(address), Some(scenario)) = (args.next(), args.next()) else {
        eprintln!("usage: probe-client <host:port> <scenario>\nscenarios: {}", scenarios::NAMES.join(", "));
        exit(2)
    };
    if !scenarios::NAMES.contains(&scenario.as_str()) {
        eprintln!("unknown scenario {scenario:?}; known: {}", scenarios::NAMES.join(", "));
        exit(2);
    }
    let _ = SCENARIO.set(scenario);
    let _ = LINES.set(args.collect());
    tokio::spawn(async {
        tokio::time::sleep(WATCHDOG).await;
        println!("CLIENT FAIL timed out");
        exit(3);
    });
    let name = std::env::var("PROBE_NAME").unwrap_or_else(|_| PLAYER.to_string());
    let ended = ClientBuilder::new()
        .set_handler(handle)
        .start(Account::offline(&name), address.as_str())
        .await;
    println!("CLIENT FAIL connection ended: {ended:?}");
    exit(2);
}

async fn handle(bot: Client, event: Event, _state: NoState) {
    if let Event::Chat(chat) = &event
    {
        let message = chat.message().to_string();
        if message.contains(READY_WORD) {
            READY.store(true, Ordering::SeqCst);
        } else if READY.load(Ordering::SeqCst) {
            println!("CLIENT CHAT {message}");
        }
    }
    if let Event::Packet(packet) = &event {
        show(packet);
    }
    if !matches!(event, Event::Spawn) || STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    let scenario = SCENARIO.get().map_or("", String::as_str);
    // The test script places blocks relative to the player: stand still first
    if let Err(error) = steps::wait_until_still(&bot).await {
        println!("CLIENT FAIL {error}");
        exit(1);
    }
    println!("CLIENT SPAWNED");
    // Nothing is touched before the world is set up: a chest opened too early is still empty
    while !READY.load(Ordering::SeqCst) {
        bot.wait_ticks(1).await;
    }
    println!("CLIENT READY");
    match scenarios::run(&bot, scenario, LINES.get().map_or(&[], Vec::as_slice)).await {
        Ok(()) => {
            println!("CLIENT PASS");
            exit(0);
        }
        Err(error) => {
            println!("CLIENT FAIL {error}");
            exit(1);
        }
    }
}

/// Prints what the server puts on the player's screen besides chat, from the moment of joining:
/// `CLIENT SHOW <what> ...`. The packets are only read, as the client received them.
fn show(packet: &ClientboundGamePacket) {
    match packet {
        ClientboundGamePacket::SetObjective(p) => match &p.method {
            Method::Add { display_name, .. } => println!("CLIENT SHOW objective {} added as {display_name}", p.objective_name),
            Method::Change { display_name, .. } => println!("CLIENT SHOW objective {} changed to {display_name}", p.objective_name),
            Method::Remove => println!("CLIENT SHOW objective {} removed", p.objective_name),
        },
        ClientboundGamePacket::SetDisplayObjective(p) => println!("CLIENT SHOW slot {:?} shows {:?}", p.slot, p.objective_name),
        ClientboundGamePacket::SetScore(p) => println!("CLIENT SHOW score {} {} = {}", p.objective_name, p.owner, p.score as i32),
        ClientboundGamePacket::ResetScore(p) => println!("CLIENT SHOW score {:?} {} reset", p.objective_name, p.owner),
        ClientboundGamePacket::SetTitleText(p) => println!("CLIENT SHOW title {}", p.text),
        ClientboundGamePacket::SetSubtitleText(p) => println!("CLIENT SHOW subtitle {}", p.text),
        ClientboundGamePacket::SetActionBarText(p) => println!("CLIENT SHOW actionbar {}", p.text),
        ClientboundGamePacket::TabList(p) => println!("CLIENT SHOW tablist {} / {}", p.header, p.footer),
        ClientboundGamePacket::BossEvent(p) => match &p.operation {
            Operation::Add(add) => println!("CLIENT SHOW bossbar added {} at {}", add.name, add.progress),
            Operation::Remove => println!("CLIENT SHOW bossbar removed"),
            Operation::UpdateProgress(progress) => println!("CLIENT SHOW bossbar at {progress}"),
            Operation::UpdateName(name) => println!("CLIENT SHOW bossbar named {name}"),
            _ => {}
        },
        ClientboundGamePacket::SetPlayerTeam(p) => match &p.method {
            TeamMethod::Add((team, players)) => println!("CLIENT SHOW team {} added with prefix {:?} colour {:?} members {players:?}", p.name, team.player_prefix.to_string(), team.color),
            TeamMethod::Change(team) => println!("CLIENT SHOW team {} changed to prefix {:?} colour {:?}", p.name, team.player_prefix.to_string(), team.color),
            TeamMethod::Remove => println!("CLIENT SHOW team {} removed", p.name),
            TeamMethod::Join(players) => println!("CLIENT SHOW team {} joined by {players:?}", p.name),
            TeamMethod::Leave(players) => println!("CLIENT SHOW team {} left by {players:?}", p.name),
        },
        // Amplifier 0 is level I, as in the plugin API; the duration is in ticks
        ClientboundGamePacket::UpdateMobEffect(p) => println!("CLIENT SHOW effect {:?} amplifier {} for {} ticks", p.mob_effect, p.data.amplifier, p.data.duration),
        ClientboundGamePacket::RemoveMobEffect(p) => println!("CLIENT SHOW effect {:?} removed", p.effect),
        ClientboundGamePacket::SetHealth(p) => println!("CLIENT SHOW health {:.1} food {}", p.health, p.food),
        ClientboundGamePacket::PlayerAbilities(p) => println!("CLIENT SHOW abilities flying={} can_fly={}", p.flags.flying, p.flags.can_fly),
        // The world the player is put into: on joining and on every change of world
        ClientboundGamePacket::Login(p) => println!("CLIENT SHOW world {}", p.common.dimension),
        ClientboundGamePacket::Respawn(p) => println!("CLIENT SHOW world {}", p.common.dimension),
        // The border is sent whole on joining and on every change of world, then only what changes
        ClientboundGamePacket::InitializeBorder(p) => println!("CLIENT SHOW border {} -> {} around {} {}", p.old_size, p.new_size, p.new_center_x, p.new_center_z),
        ClientboundGamePacket::SetBorderSize(p) => println!("CLIENT SHOW border set to {}", p.size),
        ClientboundGamePacket::SetBorderLerpSize(p) => println!("CLIENT SHOW border moves {} -> {} in {}", p.old_size, p.new_size, p.lerp_time),
        ClientboundGamePacket::GameEvent(p) if matches!(p.event, WorldEvent::StartRaining | WorldEvent::StopRaining) => println!("CLIENT SHOW weather {:?}", p.event),
        ClientboundGamePacket::RecipeBookAdd(p) => println!(
            "CLIENT SHOW recipe book {} entries replace={} ending with {}",
            p.entries.len(),
            p.replace,
            craft::describe_last(&p.entries, RECIPES_SHOWN)
        ),
        // Positions of sounds arrive in eighths of a block
        ClientboundGamePacket::Sound(p) => println!(
            "CLIENT SHOW sound {:?} in {:?} at {} {} {} volume {} pitch {} seed {}",
            p.sound,
            p.source,
            f64::from(p.x) / 8.0,
            f64::from(p.y) / 8.0,
            f64::from(p.z) / 8.0,
            p.volume,
            p.pitch,
            p.seed
        ),
        ClientboundGamePacket::SoundEntity(p) => println!("CLIENT SHOW entity sound {:?} in {:?} volume {} pitch {} seed {}", p.sound, p.source, p.volume, p.pitch, p.seed),
        ClientboundGamePacket::StopSound(p) => println!("CLIENT SHOW sound stopped name {:?} in {:?}", p.name.as_ref().map(ToString::to_string), p.source),
        ClientboundGamePacket::LevelParticles(p) => println!(
            "CLIENT SHOW particles {:?} x{} at {} {} {} spread {} {} {} speed {} far={}",
            p.particle, p.count, p.pos.x, p.pos.y, p.pos.z, p.x_dist, p.y_dist, p.z_dist, p.x_max_speed, p.override_limiter
        ),
        ClientboundGamePacket::PlayerInfoUpdate(p) => {
            for entry in &p.entries {
                if let Some(name) = &entry.display_name {
                    println!("CLIENT SHOW listname {} = {name}", entry.profile.name);
                }
            }
        }
        _ => {}
    }
}
