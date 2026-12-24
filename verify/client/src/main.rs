//! Test client for the runtime checks: joins an offline-mode test server and plays one scenario.
//!
//!   probe-client <host:port> <scenario> [chat line ...]
//!
//! After the scenario started, every chat message the client receives is printed as `CLIENT CHAT ...`.
//!
//! Prints lines starting with `CLIENT`; exit code 0 means every step of the scenario held.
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

use azalea::{NoState, prelude::*};

const WATCHDOG: Duration = Duration::from_secs(90);
/// `Event::Spawn` fires again after a reconnect; the scenario must run once.
static STARTED: AtomicBool = AtomicBool::new(false);
static SCENARIO: OnceLock<String> = OnceLock::new();
/// What the `chat` scenario sends, one line at a time.
static LINES: OnceLock<Vec<String>> = OnceLock::new();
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
    let ended = ClientBuilder::new()
        .set_handler(handle)
        .start(Account::offline("probe"), address.as_str())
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
