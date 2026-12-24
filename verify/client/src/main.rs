//! Test client: joins an offline-mode test server, waits for a chest next to it, opens the
//! chest and moves an item from slot 0 to slot 5, then reopens it to read the server's view.
//!
//! Prints lines starting with `CLIENT`; exit code 0 means every step worked.
use std::{
    error::Error,
    process::exit,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

use azalea::{
    BlockPos, NoState,
    container::ContainerHandle,
    prelude::*,
    registry::{
        builtin::{BlockKind, ItemKind},
        item::ItemStack,
    },
};

type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

const FROM_SLOT: usize = 0;
const TO_SLOT: usize = 5;
/// The chest is placed one block from the client; a generated chest further away is not ours.
const REACH: i32 = 2;
/// `Event::Spawn` fires again after a reconnect; the flow must run once.
static STARTED: AtomicBool = AtomicBool::new(false);

#[tokio::main]
async fn main() {
    let address = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: probe-client <host:port>");
        exit(2)
    });
    tokio::spawn(async {
        tokio::time::sleep(Duration::from_secs(90)).await;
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
    if !matches!(event, Event::Spawn) || STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    match run(&bot).await {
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

fn chest_within_reach(bot: &Client) -> Outcome<Option<BlockPos>> {
    let centre = BlockPos::from(bot.position()?);
    let world = bot.world()?;
    let world = world.read();
    for dx in -REACH..=REACH {
        for dy in -REACH..=REACH {
            for dz in -REACH..=REACH {
                let pos = BlockPos::new(centre.x + dx, centre.y + dy, centre.z + dz);
                let is_chest = world.get_block_state(pos).is_some_and(|state| BlockKind::from(state) == BlockKind::Chest);
                if is_chest {
                    return Ok(Some(pos));
                }
            }
        }
    }
    Ok(None)
}

fn diamond_slots(chest: &ContainerHandle) -> Outcome<Vec<usize>> {
    let contents = chest.contents().ok_or("the container is closed")?;
    Ok(contents
        .iter()
        .enumerate()
        .filter(|(_, slot)| matches!(slot, ItemStack::Present(item) if item.kind == ItemKind::Diamond))
        .map(|(index, _)| index)
        .collect())
}

async fn run(bot: &Client) -> Outcome<()> {
    println!("CLIENT SPAWNED");

    // The test script places the chest from the server console once it sees SPAWNED
    let mut chest_pos = None;
    for _ in 0..120 {
        chest_pos = chest_within_reach(bot)?;
        if chest_pos.is_some() {
            break;
        }
        bot.wait_ticks(5).await;
    }
    let chest_pos = chest_pos.ok_or("no chest appeared near the client")?;
    println!("CLIENT CHEST {chest_pos:?}");
    bot.wait_ticks(20).await;

    let chest = bot.open_container_at(chest_pos).await?.ok_or("the chest did not open")?;
    let before = diamond_slots(&chest)?;
    println!("CLIENT OPENED diamonds in slots {before:?}");
    if before != [FROM_SLOT] {
        return Err(format!("expected the diamond in slot {FROM_SLOT}, found {before:?}").into());
    }

    chest.left_click(FROM_SLOT);
    bot.wait_ticks(5).await;
    chest.left_click(TO_SLOT);
    bot.wait_ticks(10).await;
    println!("CLIENT CLICKED diamonds in slots {:?}", diamond_slots(&chest)?);
    chest.close();
    bot.wait_ticks(10).await;

    // What the server sends on reopening is what it stored, not what this client predicted
    let chest = bot.open_container_at(chest_pos).await?.ok_or("the chest did not reopen")?;
    let after = diamond_slots(&chest)?;
    println!("CLIENT REOPENED diamonds in slots {after:?}");
    if after != [TO_SLOT] {
        return Err(format!("expected the diamond in slot {TO_SLOT} after the clicks, found {after:?}").into());
    }
    Ok(())
}
