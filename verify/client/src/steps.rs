//! Small steps the scenarios are built from. Everything read here is what the server sent.
use std::error::Error;

use azalea::{
    BlockPos,
    container::{handle::ContainerHandleRef, slot_ref::SlotRef},
    prelude::*,
    registry::{
        builtin::{BlockKind, ItemKind},
        item::ItemStack,
    },
};

pub type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// The test script places blocks one block from the client; a generated chest further away is not ours.
const REACH: i32 = 2;
pub const PATIENCE_TICKS: usize = 100;

pub fn fail<T>(message: impl Into<String>) -> Outcome<T> {
    Err(message.into().into())
}

/// Waits until the player has not moved for a second (it falls to the ground after joining).
pub async fn wait_until_still(bot: &Client) -> Outcome<()> {
    const STILL_TICKS: usize = 20;
    let mut last = bot.position()?;
    let mut still = 0;
    for _ in 0..PATIENCE_TICKS * 4 {
        bot.wait_ticks(1).await;
        let now = bot.position()?;
        still = if now == last { still + 1 } else { 0 };
        last = now;
        if still >= STILL_TICKS {
            return Ok(());
        }
    }
    fail("the player never came to rest")
}

/// The screen the client has open now; id 0 is the player's own inventory.
pub fn screen(bot: &Client) -> Outcome<ContainerHandleRef> {
    Ok(bot.get_container()?)
}

/// Kind and count of the stack in a slot; `None` for an empty slot and for a slot of a closed screen.
fn kind_of(slot: &SlotRef) -> Option<(ItemKind, i32)> {
    slot.map_item(|stack| match stack {
        ItemStack::Present(item) => Some((item.kind, item.count)),
        ItemStack::Empty => None,
    })
    .ok()
    .flatten()
}

pub fn item_at(screen: &ContainerHandleRef, slot: usize) -> Outcome<Option<ItemKind>> {
    let slots = screen.slots().map_err(|_| "the screen is not open any more")?;
    Ok(slots.get(slot).and_then(kind_of).map(|(kind, _)| kind))
}

pub fn expect_item(screen: &ContainerHandleRef, slot: usize, expected: Option<ItemKind>) -> Outcome<()> {
    let found = item_at(screen, slot)?;
    if found == expected { Ok(()) } else { fail(format!("slot {slot}: expected {expected:?}, found {found:?}")) }
}

/// Slots of the open screen that belong to the player, as (slot index, kind, count).
pub fn own_slots(bot: &Client) -> Outcome<Vec<(usize, ItemKind, i32)>> {
    let screen = screen(bot)?;
    let slots = screen.slots().map_err(|_| "no screen")?;
    let skip = if screen.id() == 0 { 0 } else { screen.contents().map_err(|_| "no screen")?.len() };
    Ok(slots
        .iter()
        .enumerate()
        .skip(skip)
        .filter_map(|(index, stack)| kind_of(stack).map(|(kind, count)| (index, kind, count)))
        .collect())
}

/// How many of `kind` the player holds, not counting the menu's own slots.
pub fn owned(bot: &Client, kind: ItemKind) -> Outcome<i32> {
    Ok(own_slots(bot)?.iter().filter(|(_, found, _)| *found == kind).map(|(_, _, count)| count).sum())
}

pub fn own_slot_with(bot: &Client, kind: ItemKind) -> Outcome<usize> {
    let slots = own_slots(bot)?;
    let found = slots.iter().find(|(_, found, _)| *found == kind);
    found.map(|(index, _, _)| *index).ok_or_else(|| format!("the player holds no {kind:?}").into())
}

/// As `own_slot_with`, for the first look into the inventory. The word that the setup is done comes
/// as chat, and can overtake the items the setup gave, which the server sends with its next tick.
pub async fn wait_own_slot_with(bot: &Client, kind: ItemKind) -> Outcome<usize> {
    for _ in 0..PATIENCE_TICKS {
        if let Ok(slot) = own_slot_with(bot, kind) {
            return Ok(slot);
        }
        bot.wait_ticks(1).await;
    }
    own_slot_with(bot, kind)
}

pub fn expect_owned(bot: &Client, kind: ItemKind, expected: i32) -> Outcome<()> {
    let found = owned(bot, kind)?;
    if found == expected { Ok(()) } else { fail(format!("expected to hold {expected} {kind:?}, holds {found}")) }
}

pub async fn wait_owned(bot: &Client, kind: ItemKind, expected: i32) -> Outcome<()> {
    for _ in 0..PATIENCE_TICKS {
        if owned(bot, kind)? == expected {
            return Ok(());
        }
        bot.wait_ticks(1).await;
    }
    expect_owned(bot, kind, expected)
}

/// Waits for the server to open a screen other than `previous` and to send its items.
pub async fn wait_for_screen(bot: &Client, previous: i32) -> Outcome<ContainerHandleRef> {
    for _ in 0..PATIENCE_TICKS {
        let screen = screen(bot)?;
        let filled = screen.contents().is_ok_and(|slots| slots.iter().any(|slot| kind_of(slot).is_some()));
        if screen.id() != 0 && screen.id() != previous && filled {
            return Ok(screen);
        }
        bot.wait_ticks(1).await;
    }
    fail(format!("no new screen opened (still on screen {})", screen(bot)?.id()))
}

/// Right-clicks the block at `pos` and waits for its screen. azalea's own `open_container_at`
/// is not used: it stops waiting at the first inventory packet, also one for the player's own
/// inventory, and then reports that nothing opened.
pub async fn open_block(bot: &Client, pos: BlockPos) -> Outcome<ContainerHandleRef> {
    const ATTEMPTS: usize = 3;
    let mut last = fail("the block was never clicked");
    for _ in 0..ATTEMPTS {
        bot.block_interact(pos);
        last = wait_for_screen(bot, 0).await;
        if last.is_ok() {
            break;
        }
    }
    last
}

pub async fn wait_closed(bot: &Client) -> Outcome<()> {
    for _ in 0..PATIENCE_TICKS {
        if screen(bot)?.id() == 0 {
            return Ok(());
        }
        bot.wait_ticks(1).await;
    }
    fail("the screen did not close")
}

pub async fn run_command(bot: &Client, command: &str, previous: i32) -> Outcome<ContainerHandleRef> {
    bot.chat(format!("/{command}"));
    wait_for_screen(bot, previous).await
}

pub async fn wait_for_chest(bot: &Client) -> Outcome<BlockPos> {
    wait_for_block(bot, BlockKind::Chest).await
}

pub fn block_at(bot: &Client, pos: BlockPos) -> Outcome<Option<BlockKind>> {
    Ok(bot.world()?.read().get_block_state(pos).map(BlockKind::from))
}

/// A block of this kind that the test script placed within reach.
pub async fn wait_for_block(bot: &Client, kind: BlockKind) -> Outcome<BlockPos> {
    for _ in 0..PATIENCE_TICKS {
        let centre = BlockPos::from(bot.position()?);
        let world = bot.world()?;
        for dx in -REACH..=REACH {
            for dy in -REACH..=REACH {
                for dz in -REACH..=REACH {
                    let pos = BlockPos::new(centre.x + dx, centre.y + dy, centre.z + dz);
                    let state = world.read().get_block_state(pos);
                    if state.is_some_and(|state| BlockKind::from(state) == kind) {
                        return Ok(pos);
                    }
                }
            }
        }
        bot.wait_ticks(5).await;
    }
    fail(format!("no {kind:?} appeared next to the client"))
}
