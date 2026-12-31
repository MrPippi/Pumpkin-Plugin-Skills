//! Other ways to move an item out of (or into) a menu than a plain or shift click.
//!
//! Each `menu-op` scenario takes two words: the menu (`shop`, the template's confirmation dialog,
//! or `unsafe`, the fixture that keeps the defaults) and the operation. The same clicks are sent
//! to both, and the run against `unsafe` shows that they do move items. Whether something moved is
//! read from a menu opened afterwards, whose content the server sends, never from what the client
//! predicted when it clicked.
use azalea::{
    container::handle::ContainerHandleRef,
    ecs::query::With,
    entity::metadata::ItemItem,
    inventory::operations::{
        CloneClick, ClickOperation, PickupAllClick, PickupClick, QuickCraftClick, QuickCraftKind, QuickCraftStatus, QuickMoveClick, SwapClick,
        ThrowClick,
    },
    prelude::*,
    registry::{builtin::ItemKind, item::ItemStack},
};

use crate::steps::{Outcome, expect_item, fail, own_slots, owned, run_command, screen, wait_closed, wait_for_screen, wait_own_slot_with};

/// The slot of the button in both menus: the bread of the dialog, the diamond of the fixture.
const BUTTON: usize = 4;
const FIRST_OFFER: usize = 0;
const CONFIRM: usize = 11;
/// The `target_slot` of a swap click that means the off hand (the F key).
const OFF_HAND: u8 = 40;
/// Empty in both menus.
const EMPTY_SLOTS: [u16; 2] = [0, 1];
/// Ticks between clicks, and for the server to act on the last one.
const CLICK_TICKS: usize = 3;
const SETTLE_TICKS: usize = 20;

/// What is counted before and after: everything the scenarios give or could take.
const COUNTED: &[ItemKind] = &[ItemKind::Bread, ItemKind::Diamond, ItemKind::Emerald, ItemKind::Stone];

async fn open_menu(bot: &Client, menu: &str) -> Outcome<ContainerHandleRef> {
    match menu {
        "shop" => {
            let shop = run_command(bot, "shop", 0).await?;
            shop.left_click(FIRST_OFFER);
            let confirm = wait_for_screen(bot, shop.id()).await?;
            expect_item(&confirm, BUTTON, Some(ItemKind::Bread))?;
            Ok(confirm)
        }
        "unsafe" => {
            let opened = run_command(bot, "unsafe", 0).await?;
            expect_item(&opened, BUTTON, Some(ItemKind::Diamond))?;
            Ok(opened)
        }
        other => fail(format!("unknown menu {other}")),
    }
}

async fn close(bot: &Client) -> Outcome<()> {
    screen(bot)?.send_close();
    wait_closed(bot).await?;
    bot.wait_ticks(SETTLE_TICKS).await;
    Ok(())
}

fn totals(bot: &Client) -> Outcome<Vec<(ItemKind, i32)>> {
    COUNTED.iter().map(|kind| Ok((*kind, owned(bot, *kind)?))).collect()
}

fn print_owned(found: &[(ItemKind, i32)]) {
    for (kind, count) in found.iter().filter(|(_, count)| *count > 0) {
        println!("CLIENT OWNS {kind:?} x{count}");
    }
}

/// The items lying in the world, as `CLIENT DROPPED <item> x<count>`. The world itself drops an
/// item now and then, so a scenario asks for the kind of item it cares about.
fn print_dropped(bot: &Client) -> Outcome<()> {
    for entity in bot.nearest_entities::<With<ItemItem>>()? {
        if let ItemStack::Present(stack) = &entity.component::<ItemItem>()?.0 {
            println!("CLIENT DROPPED {:?} x{}", stack.kind, stack.count);
        }
    }
    Ok(())
}

/// The item the player holds besides the button's: what a drag or a double click starts from.
fn held_slot(bot: &Client) -> Outcome<usize> {
    let (slot, _, _) = *own_slots(bot)?.first().ok_or("the player holds nothing")?;
    Ok(slot)
}

async fn operate(bot: &Client, opened: &ContainerHandleRef, operation: &str) -> Outcome<()> {
    match operation {
        // Number keys 1 and 9 while pointing at the button
        "swap" => {
            for hotbar in [0, 8] {
                opened.click(SwapClick { source_slot: BUTTON as u16, target_slot: hotbar });
                bot.wait_ticks(CLICK_TICKS).await;
            }
        }
        // The drop key and control + drop key while pointing at the button
        "drop" => {
            opened.click(ThrowClick::Single { slot: BUTTON as u16 });
            bot.wait_ticks(CLICK_TICKS).await;
            opened.click(ThrowClick::All { slot: BUTTON as u16 });
            bot.wait_ticks(CLICK_TICKS).await;
        }
        // Pick up an own stack and double-click: collects every equal item on the screen
        "collect" => {
            let slot = held_slot(bot)?;
            opened.left_click(slot);
            bot.wait_ticks(CLICK_TICKS).await;
            opened.click(PickupAllClick { slot: slot as u16, reversed: false });
            bot.wait_ticks(CLICK_TICKS).await;
            opened.left_click(slot);
        }
        // Pick up an own stack and drag it over two empty menu slots
        "drag" => {
            opened.left_click(held_slot(bot)?);
            bot.wait_ticks(CLICK_TICKS).await;
            drag(bot, opened).await;
        }
        other => return fail(format!("unknown operation {other}")),
    }
    bot.wait_ticks(SETTLE_TICKS).await;
    Ok(())
}

async fn drag(bot: &Client, opened: &ContainerHandleRef) {
    drag_over(bot, opened, QuickCraftKind::Left, &EMPTY_SLOTS).await;
}

async fn drag_over(bot: &Client, opened: &ContainerHandleRef, kind: QuickCraftKind, slots: &[u16]) {
    // azalea 0.18.0 has no `From` for this variant
    let step = |status| ClickOperation::QuickCraft(QuickCraftClick { kind: kind.clone(), status });
    opened.click(step(QuickCraftStatus::Start));
    for &slot in slots {
        opened.click(step(QuickCraftStatus::Add { slot }));
    }
    opened.click(step(QuickCraftStatus::End));
    bot.wait_ticks(CLICK_TICKS).await;
}

/// Fails when the player holds something else after the operation than before it.
fn expect_unchanged(before: &[(ItemKind, i32)], after: &[(ItemKind, i32)]) -> Outcome<()> {
    let changes: Vec<String> = before
        .iter()
        .zip(after)
        .filter(|((_, was), (_, is))| was != is)
        .map(|((kind, was), (_, is))| format!("{kind:?} {was} -> {is}"))
        .collect();
    if changes.is_empty() { Ok(()) } else { fail(format!("the inventory changed: {}", changes.join(", "))) }
}

/// `menu-op <shop|unsafe> <swap|drop|collect|drag>`
pub async fn menu_op(bot: &Client, lines: &[String]) -> Outcome<()> {
    let [menu, operation] = lines else { return fail("expected a menu and an operation") };
    let opened = open_menu(bot, menu).await?;
    let before = totals(bot)?;
    operate(bot, &opened, operation).await?;
    print_dropped(bot)?;
    close(bot).await?;
    open_menu(bot, menu).await?;
    expect_unchanged(&before, &totals(bot)?)?;
    println!("CLIENT UNCHANGED after {operation}");
    Ok(())
}

/// `drag-carried <shop|unsafe> <drag|keep>`: picks a stack up in the player's own inventory, opens
/// the menu while it is on the cursor, drags it over two empty slots (`keep` leaves it alone) and
/// prints what the player holds afterwards.
pub async fn drag_carried(bot: &Client, lines: &[String]) -> Outcome<()> {
    let [menu, operation] = lines else { return fail("expected a menu and drag or keep") };
    let own = screen(bot)?;
    own.left_click(wait_own_slot_with(bot, ItemKind::Emerald).await?);
    bot.wait_ticks(SETTLE_TICKS).await;
    let command = if menu == "shop" { "shop" } else { "unsafe" };
    let opened = run_command(bot, command, 0).await?;
    print_owned(&totals(bot)?);
    if operation == "drag" {
        drag(bot, &opened).await;
        bot.wait_ticks(SETTLE_TICKS).await;
    }
    print_dropped(bot)?;
    close(bot).await?;
    run_command(bot, command, 0).await?;
    println!("CLIENT AFTER {} emerald(s)", owned(bot, ItemKind::Emerald)?);
    Ok(())
}

/// The click that pressing the confirm button with `way` sends.
fn press(way: &str) -> Outcome<ClickOperation> {
    let slot = CONFIRM as u16;
    Ok(match way {
        "left" => PickupClick::Left { slot: Some(slot) }.into(),
        "right" => PickupClick::Right { slot: Some(slot) }.into(),
        "shift" => QuickMoveClick::Left { slot }.into(),
        "shift-right" => QuickMoveClick::Right { slot }.into(),
        "middle" => CloneClick { slot }.into(),
        "drop-key" => ThrowClick::Single { slot }.into(),
        "control-drop" => ThrowClick::All { slot }.into(),
        "number-key" => SwapClick { source_slot: slot, target_slot: 0 }.into(),
        "offhand" => SwapClick { source_slot: slot, target_slot: OFF_HAND }.into(),
        other => return fail(format!("unknown way to press a button: {other}")),
    })
}

/// `buy-and-count [way ...]`: buys the first offer with whatever the test script put into the
/// inventory, then prints what the player holds according to the server. The confirm button is
/// pressed once with each way named (none: a left click). Only `left` and `right` may close the
/// menu; after any other way it must still be open. A line starting with `/` is said in chat
/// while the menu is open.
pub async fn buy_and_count(bot: &Client, lines: &[String]) -> Outcome<()> {
    let confirm = open_menu(bot, "shop").await?;
    let left = ["left".to_string()];
    let ways = if lines.is_empty() { &left[..] } else { lines };
    for way in ways {
        if way.starts_with('/') {
            bot.chat(way.as_str());
            bot.wait_ticks(SETTLE_TICKS).await;
            continue;
        }
        confirm.click(press(way)?);
        if way == "left" || way == "right" {
            wait_closed(bot).await?;
        } else {
            bot.wait_ticks(SETTLE_TICKS).await;
            if screen(bot)?.id() != confirm.id() {
                return fail(format!("the menu did not stay open after {way}"));
            }
            println!("CLIENT MENU still open after {way}");
        }
    }
    if screen(bot)?.id() != 0 {
        screen(bot)?.send_close();
        wait_closed(bot).await?;
    }
    bot.wait_ticks(SETTLE_TICKS).await;
    print_dropped(bot)?;
    run_command(bot, "shop", 0).await?;
    print_owned(&totals(bot)?);
    Ok(())
}

/// `probe-drag <shop|unsafe> [left|right]`: opens the menu, has the probe plugin put a stack on the
/// cursor and drags it over two empty menu slots. With `left` or `right` it is a drag of that
/// mouse button that also crosses the confirm button. The probe answers say what the server has on
/// the cursor.
pub async fn probe_drag(bot: &Client, lines: &[String]) -> Outcome<()> {
    let (menu, across) = match lines {
        [menu] => (menu, None),
        [menu, kind] if kind == "left" => (menu, Some(QuickCraftKind::Left)),
        [menu, kind] if kind == "right" => (menu, Some(QuickCraftKind::Right)),
        _ => return fail("expected a menu and optionally left or right"),
    };
    let opened = open_menu(bot, menu).await?;
    bot.chat("/probe hand cursor");
    bot.wait_ticks(SETTLE_TICKS).await;
    match across {
        None => drag(bot, &opened).await,
        Some(kind) => drag_over(bot, &opened, kind, &[EMPTY_SLOTS[0], CONFIRM as u16, EMPTY_SLOTS[1]]).await,
    }
    bot.wait_ticks(SETTLE_TICKS).await;
    bot.chat("/probe hand held");
    bot.wait_ticks(SETTLE_TICKS).await;
    close(bot).await?;
    open_menu(bot, menu).await?;
    print_owned(&totals(bot)?);
    Ok(())
}

/// `offhand <shop|unsafe>`: the F key on the button, then the probe plugin says what the server
/// has in the off hand.
pub async fn offhand(bot: &Client, lines: &[String]) -> Outcome<()> {
    let [menu] = lines else { return fail("expected a menu") };
    let opened = open_menu(bot, menu).await?;
    opened.click(SwapClick { source_slot: BUTTON as u16, target_slot: OFF_HAND });
    bot.wait_ticks(SETTLE_TICKS).await;
    close(bot).await?;
    bot.chat("/probe hand off");
    bot.wait_ticks(SETTLE_TICKS).await;
    Ok(())
}
