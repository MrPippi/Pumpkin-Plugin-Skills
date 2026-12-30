//! The scenarios. Slot numbers and items are those of the menus under test.
use azalea::{
    BlockPos,
    prelude::*,
    registry::builtin::{BlockKind, ItemKind},
};

use crate::{
    craft,
    menu_ops, mobs,
    steps::{
        Outcome, block_at, expect_item, expect_owned, fail, open_block, own_slot_with, own_slots, run_command, screen, wait_closed,
        wait_for_block, wait_for_chest, wait_for_screen, wait_owned, wait_until_still,
    },
};

pub const NAMES: &[&str] = &["join", "chat", "inventory", "column", "state", "mine", "chest", "chest-after-menu", "buy", "poor", "pages", "steal", "stale", "take-unsafe", "menu-op", "drag-carried", "buy-and-count", "probe-drag", "offhand", "leave", "craft", "craft-table", "smelt", "mobs"];

const MENU_SLOTS: usize = 27;
const FIRST_OFFER: usize = 0;
const NEXT_PAGE: usize = 26;
const PREVIOUS_PAGE: usize = 18;
const SUBJECT: usize = 4;
const CONFIRM: usize = 11;
/// The test script gives this many emeralds in the scenarios that pay.
const PURSE: i32 = 10;
/// The first offer: 8 bread for 1 emerald.
const BREAD: i32 = 8;

/// Ticks to wait for the answers to one chat line.
const ANSWER_TICKS: usize = 30;

/// Where the `column` scenario looks: this far east of the player, this many blocks up.
const COLUMN_EAST: i32 = 2;
const COLUMN_HEIGHT: i32 = 8;

pub async fn run(bot: &Client, scenario: &str, lines: &[String]) -> Outcome<()> {
    match scenario {
        // Joining is the whole scenario: what matters is what the server logged
        "join" => {
            bot.wait_ticks(20).await;
            Ok(())
        }
        // Says each line (a command starts with `/`, `~40` waits 40 ticks); the answers are printed by the chat handler
        "chat" => say(bot, lines).await,
        // As `chat`, then prints what the player holds: `CLIENT OWNS <item> x<count>` per slot
        "inventory" => {
            say(bot, lines).await?;
            for (_, kind, count) in own_slots(bot)? {
                println!("CLIENT OWNS {kind:?} x{count}");
            }
            Ok(())
        }
        // As `chat`, then prints the blocks two to the east of where the player stood at the start,
        // from feet level upwards: `CLIENT COLUMN +<dy> <block>`
        "column" => {
            wait_until_still(bot).await?;
            let feet = BlockPos::from(bot.position()?);
            say(bot, lines).await?;
            for dy in 0..COLUMN_HEIGHT {
                let kind = block_at(bot, BlockPos::new(feet.x + COLUMN_EAST, feet.y + dy, feet.z))?;
                println!("CLIENT COLUMN +{dy} {kind:?}");
            }
            Ok(())
        }
        // As `chat`, then prints where the player is and how it is doing, as the client knows it
        "state" => {
            // The spawn point differs from world to world: positions are compared with the start
            wait_until_still(bot).await?;
            let start = bot.position()?;
            say(bot, lines).await?;
            let at = bot.position()?;
            let mode = bot.tab_list()?.get(&bot.uuid()).map(|info| info.gamemode);
            println!("CLIENT STATE moved {:.1} {:.1} {:.1}", (at.x - start.x).abs(), (at.y - start.y).abs(), (at.z - start.z).abs());
            println!("CLIENT STATE health {:.1} food {} level {}", bot.health()?, bot.hunger()?.food, bot.experience()?.level);
            println!("CLIENT STATE mode {mode:?}");
            // Only comparable between runs on the same world seed, or after a teleport to fixed coordinates
            println!("CLIENT STATE at {:.1} {:.1} {:.1}", at.x, at.y, at.z);
            Ok(())
        }
        "mine" => mine(bot).await,
        "chest" => chest(bot).await,
        "chest-after-menu" => {
            let shop = run_command(bot, "shop", 0).await?;
            shop.send_close();
            wait_closed(bot).await?;
            chest(bot).await
        }
        "buy" => buy(bot).await,
        "poor" => poor(bot).await,
        "pages" => pages(bot).await,
        "steal" => steal(bot).await,
        "stale" => stale(bot).await,
        "take-unsafe" => take_unsafe(bot).await,
        "menu-op" => menu_ops::menu_op(bot, lines).await,
        "drag-carried" => menu_ops::drag_carried(bot, lines).await,
        "buy-and-count" => menu_ops::buy_and_count(bot, lines).await,
        "probe-drag" => menu_ops::probe_drag(bot, lines).await,
        "offhand" => menu_ops::offhand(bot, lines).await,
        "craft" => craft::craft(bot, lines).await,
        "craft-table" => craft::craft_table(bot, lines).await,
        "smelt" => craft::smelt(bot, lines).await,
        "mobs" => mobs::mobs(bot, lines).await,
        // `leave open`: disconnect with the menu open. `leave chest`: the same player uses a chest.
        "leave" => match lines.first().map(String::as_str) {
            Some("open") => {
                run_command(bot, "shop", 0).await?;
                println!("CLIENT LEAVING with the menu open");
                Ok(())
            }
            _ => chest(bot).await,
        },
        other => fail(format!("unknown scenario {other}")),
    }
}

pub async fn say(bot: &Client, lines: &[String]) -> Outcome<()> {
    for line in lines {
        // `~40` waits 40 ticks without saying anything
        match line.strip_prefix('~').map(str::parse::<usize>) {
            Some(Ok(ticks)) => bot.wait_ticks(ticks).await,
            Some(Err(_)) => return fail(format!("{line} is not a wait in ticks")),
            None => {
                bot.chat(line.as_str());
                bot.wait_ticks(ANSWER_TICKS).await;
            }
        }
    }
    Ok(())
}

/// Mines the gold block the test script placed and reports what the server made of it.
async fn mine(bot: &Client) -> Outcome<()> {
    let pos = wait_for_block(bot, BlockKind::GoldBlock).await?;
    bot.mine(pos).await;
    // The server corrects the client's prediction when it refuses the break
    bot.wait_ticks(40).await;
    match block_at(bot, pos)? {
        Some(BlockKind::GoldBlock) => println!("CLIENT BLOCK kept"),
        other => println!("CLIENT BLOCK gone ({other:?})"),
    }
    Ok(())
}

/// A chest the test script placed: move its diamond from slot 0 to slot 5 and read it back.
async fn chest(bot: &Client) -> Outcome<()> {
    let pos = wait_for_chest(bot).await?;
    bot.wait_ticks(20).await;
    let opened = open_block(bot, pos).await?;
    expect_item(&opened, 0, Some(ItemKind::Diamond))?;
    opened.left_click(0usize);
    bot.wait_ticks(5).await;
    opened.left_click(5usize);
    bot.wait_ticks(10).await;
    opened.send_close();
    wait_closed(bot).await?;
    bot.wait_ticks(10).await;
    // What the server sends on reopening is what it stored, not what this client predicted
    let reopened = open_block(bot, pos).await?;
    expect_item(&reopened, 0, None)?;
    expect_item(&reopened, 5, Some(ItemKind::Diamond))?;
    println!("CLIENT CHEST moved the diamond");
    Ok(())
}

async fn buy(bot: &Client) -> Outcome<()> {
    wait_owned(bot, ItemKind::Emerald, PURSE).await?;
    let shop = run_command(bot, "shop", 0).await?;
    expect_item(&shop, FIRST_OFFER, Some(ItemKind::Bread))?;
    shop.left_click(FIRST_OFFER);
    let confirm = wait_for_screen(bot, shop.id()).await?;
    expect_item(&confirm, CONFIRM, Some(ItemKind::LimeWool))?;
    confirm.left_click(CONFIRM);
    wait_closed(bot).await?;
    wait_owned(bot, ItemKind::Bread, BREAD).await?;
    expect_owned(bot, ItemKind::Emerald, PURSE - 1)?;
    println!("CLIENT BOUGHT {BREAD} bread for 1 emerald");
    Ok(())
}

async fn poor(bot: &Client) -> Outcome<()> {
    let shop = run_command(bot, "shop", 0).await?;
    shop.left_click(FIRST_OFFER);
    let confirm = wait_for_screen(bot, shop.id()).await?;
    confirm.left_click(CONFIRM);
    wait_closed(bot).await?;
    bot.wait_ticks(20).await;
    expect_owned(bot, ItemKind::Bread, 0)?;
    println!("CLIENT REFUSED without emeralds");
    Ok(())
}

async fn pages(bot: &Client) -> Outcome<()> {
    let first = run_command(bot, "shop", 0).await?;
    expect_item(&first, FIRST_OFFER, Some(ItemKind::Bread))?;
    expect_item(&first, PREVIOUS_PAGE, None)?;
    first.left_click(NEXT_PAGE);
    let second = wait_for_screen(bot, first.id()).await?;
    expect_item(&second, FIRST_OFFER, Some(ItemKind::Bookshelf))?;
    expect_item(&second, NEXT_PAGE, None)?;
    second.left_click(PREVIOUS_PAGE);
    let back = wait_for_screen(bot, second.id()).await?;
    expect_item(&back, FIRST_OFFER, Some(ItemKind::Bread))?;
    // The menu still answers after two switches: its record survived the close events
    back.left_click(FIRST_OFFER);
    let confirm = wait_for_screen(bot, back.id()).await?;
    expect_item(&confirm, CONFIRM, Some(ItemKind::LimeWool))?;
    println!("CLIENT PAGED forward and back");
    Ok(())
}

/// Tries to take a button out of the menu and to put an emerald into it.
async fn steal(bot: &Client) -> Outcome<()> {
    wait_owned(bot, ItemKind::Emerald, PURSE).await?;
    let shop = run_command(bot, "shop", 0).await?;
    shop.left_click(FIRST_OFFER);
    let confirm = wait_for_screen(bot, shop.id()).await?;
    let own_empty = MENU_SLOTS + 1;
    expect_item(&confirm, own_empty, None)?;

    confirm.left_click(SUBJECT);
    bot.wait_ticks(3).await;
    confirm.left_click(own_empty);
    bot.wait_ticks(3).await;
    confirm.shift_click(SUBJECT);
    bot.wait_ticks(3).await;
    let emeralds = own_slot_with(bot, ItemKind::Emerald)?;
    confirm.left_click(emeralds);
    bot.wait_ticks(3).await;
    confirm.left_click(0usize);
    bot.wait_ticks(3).await;
    confirm.shift_click(emeralds);
    bot.wait_ticks(20).await;

    if screen(bot)?.id() != confirm.id() {
        return fail("the menu changed while its buttons were being pulled");
    }
    expect_item(&confirm, SUBJECT, Some(ItemKind::Bread))?;
    expect_item(&confirm, 0, None)?;
    confirm.send_close();
    wait_closed(bot).await?;
    bot.wait_ticks(20).await;
    expect_owned(bot, ItemKind::Bread, 0)?;
    expect_owned(bot, ItemKind::Emerald, PURSE)?;
    println!("CLIENT KEPT OUT nothing left or entered the menu");
    Ok(())
}

/// A click sent for the shop page lands after the confirmation dialog replaced it, on the slot
/// of the confirm button. Then the confirm button is clicked twice in a row.
async fn stale(bot: &Client) -> Outcome<()> {
    wait_owned(bot, ItemKind::Emerald, PURSE).await?;
    let shop = run_command(bot, "shop", 0).await?;
    shop.left_click(FIRST_OFFER);
    shop.left_click(CONFIRM);
    let confirm = wait_for_screen(bot, shop.id()).await?;
    bot.wait_ticks(20).await;
    if screen(bot)?.id() != confirm.id() {
        return fail("the click sent for the previous menu acted on the confirmation dialog");
    }
    expect_owned(bot, ItemKind::Emerald, PURSE)?;
    expect_owned(bot, ItemKind::Bread, 0)?;
    println!("CLIENT STALE click was ignored");

    confirm.left_click(CONFIRM);
    confirm.left_click(CONFIRM);
    wait_closed(bot).await?;
    wait_owned(bot, ItemKind::Bread, BREAD).await?;
    bot.wait_ticks(20).await;
    expect_owned(bot, ItemKind::Bread, BREAD)?;
    expect_owned(bot, ItemKind::Emerald, PURSE - 1)?;
    println!("CLIENT DOUBLE click bought once");
    Ok(())
}

/// Negative control, against a menu that keeps the defaults: the item can be taken.
async fn take_unsafe(bot: &Client) -> Outcome<()> {
    let menu = run_command(bot, "unsafe", 0).await?;
    expect_item(&menu, SUBJECT, Some(ItemKind::Diamond))?;
    menu.left_click(SUBJECT);
    bot.wait_ticks(3).await;
    menu.left_click(MENU_SLOTS + 1);
    bot.wait_ticks(10).await;
    menu.send_close();
    wait_closed(bot).await?;
    bot.wait_ticks(20).await;
    let taken = crate::steps::owned(bot, ItemKind::Diamond)?;
    if taken > 0 {
        return fail(format!("took {taken} diamond out of the menu"));
    }
    Ok(())
}
