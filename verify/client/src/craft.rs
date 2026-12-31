//! Crafting and smelting as a player does them: items are put into the grid by clicks, and what
//! the result slot holds is what the server sent.
use azalea::{
    BlockPos,
    container::handle::ContainerHandleRef,
    inventory::operations::ThrowClick,
    prelude::*,
    protocol::{
        common::recipe::{RecipeDisplayData, SlotDisplayData},
        packets::game::c_recipe_book_add::RecipeBookAddEntry,
    },
    registry::builtin::{BlockKind, ItemKind},
};

use crate::{
    scenarios::say,
    steps::{Outcome, PATIENCE_TICKS, fail, item_at, own_slots, screen, wait_for_block, wait_own_slot_with},
};

/// The result slot of the player's own grid and of a crafting table.
const RESULT: usize = 0;
/// The player's own inventory screen: slots below this are the grid and the armour.
const OWN_FIRST_SLOT: usize = 9;
const FURNACE_INPUT: usize = 0;
const FURNACE_FUEL: usize = 1;
const FURNACE_RESULT: usize = 2;
const CLICK_TICKS: usize = 4;
/// Longer than the ten seconds a vanilla furnace needs for one item.
const SMELT_TICKS: usize = 300;

fn result_name(result: &SlotDisplayData) -> String {
    match result {
        SlotDisplayData::ItemStack(stack) => format!("{:?} x{}", stack.kind, stack.count),
        SlotDisplayData::Item(item) => format!("{:?}", item.item),
        other => format!("{other:?}"),
    }
}

/// The last `count` entries of a recipe book packet as `<sort> <item> x<count>`, comma separated.
pub fn describe_last(entries: &[RecipeBookAddEntry], count: usize) -> String {
    let last = &entries[entries.len().saturating_sub(count)..];
    let names = last.iter().map(|entry| match &entry.contents.display {
        RecipeDisplayData::CraftingShapeless(recipe) => format!("shapeless {}", result_name(&recipe.result)),
        RecipeDisplayData::CraftingShaped(recipe) => format!("shaped {}", result_name(&recipe.result)),
        RecipeDisplayData::Furnace(recipe) => format!("cooking {}", result_name(&recipe.result)),
        RecipeDisplayData::Stonecutter(recipe) => format!("stonecutter {}", result_name(&recipe.result)),
        RecipeDisplayData::Smithing(recipe) => format!("smithing {}", result_name(&recipe.result)),
    });
    names.collect::<Vec<_>>().join(", ")
}

fn kind(name: &str) -> Outcome<ItemKind> {
    format!("minecraft:{name}").parse::<ItemKind>().map_err(|_| format!("{name} is no item").into())
}

/// A slot of the player's own that holds `kind`; never a slot of the grid.
fn source(bot: &Client, kind: ItemKind) -> Outcome<usize> {
    let first = if screen(bot)?.id() == 0 { OWN_FIRST_SLOT } else { 0 };
    let slots = own_slots(bot)?;
    let found = slots.iter().find(|(index, found, _)| *index >= first && *found == kind);
    found.map(|(index, _, _)| *index).ok_or_else(|| format!("the player holds no {kind:?}").into())
}

/// Slots nothing is given to: the second row of the main inventory, and the last hotbar key.
const FREE_SLOT: usize = 20;
const FREE_HOTBAR: u8 = 8;
const TAKE: &str = "take ";

/// Moves one item: picks the stack up, puts one down with a right click, puts the rest back.
async fn put_one(bot: &Client, opened: &ContainerHandleRef, kind: ItemKind, to: usize) -> Outcome<()> {
    wait_own_slot_with(bot, kind).await?;
    let from = source(bot, kind)?;
    opened.left_click(from);
    bot.wait_ticks(CLICK_TICKS).await;
    opened.right_click(to);
    bot.wait_ticks(CLICK_TICKS).await;
    opened.left_click(from);
    bot.wait_ticks(CLICK_TICKS).await;
    Ok(())
}

async fn fill_grid(bot: &Client, opened: &ContainerHandleRef, grid: &str) -> Outcome<()> {
    for (index, name) in grid.split(',').enumerate() {
        if name == "-" {
            continue;
        }
        // `gravel*2`: two in this slot
        let (name, times) = name.split_once('*').unwrap_or((name, "1"));
        for _ in 0..times.parse::<usize>()? {
            put_one(bot, opened, kind(name)?, RESULT + 1 + index).await?;
        }
    }
    Ok(())
}

fn print_owned(bot: &Client) -> Outcome<()> {
    let first = if screen(bot)?.id() == 0 { OWN_FIRST_SLOT } else { 0 };
    for (_, kind, count) in own_slots(bot)?.into_iter().filter(|(index, _, _)| *index >= first) {
        println!("CLIENT OWNS {kind:?} x{count}");
    }
    Ok(())
}

/// Prints `CLIENT CRAFT offers <item>` or `CLIENT CRAFT offers nothing`, takes the result the way
/// `take` says and prints what the player then holds.
async fn take_result(bot: &Client, opened: &ContainerHandleRef, take: &str) -> Outcome<()> {
    bot.wait_ticks(CLICK_TICKS * 2).await;
    match item_at(opened, RESULT)? {
        Some(result) => {
            println!("CLIENT CRAFT offers {result:?}");
            match take {
                "shift" => opened.shift_click(RESULT),
                "left" => {
                    opened.left_click(RESULT);
                    bot.wait_ticks(CLICK_TICKS).await;
                    opened.left_click(FREE_SLOT);
                }
                "number" => opened.hotbar_swap(RESULT, FREE_HOTBAR),
                "drop" => opened.click(ThrowClick::Single { slot: RESULT as u16 }),
                other => return fail(format!("{other} is no way to take a result")),
            }
            bot.wait_ticks(CLICK_TICKS * 2).await;
            println!("CLIENT CRAFT then offers {:?}", item_at(opened, RESULT)?);
        }
        None => println!("CLIENT CRAFT offers nothing"),
    }
    print_owned(bot)
}

/// `lines`: what to say first, the four slots of the player's own grid, row by row, as item names
/// or `-` (the only line with commas), and what to say after taking the result. A first line
/// `take left|number|drop` takes it that way instead of with a shift click.
pub async fn craft(bot: &Client, lines: &[String]) -> Outcome<()> {
    let (take, lines) = way_to_take(lines);
    let (before, grid, after) = split(lines)?;
    say(bot, before).await?;
    let opened = screen(bot)?;
    fill_grid(bot, &opened, grid).await?;
    take_result(bot, &opened, take).await?;
    say(bot, after).await
}

fn way_to_take(lines: &[String]) -> (&str, &[String]) {
    match lines.first().and_then(|line| line.strip_prefix(TAKE)) {
        Some(take) => (take, &lines[1..]),
        None => ("shift", lines),
    }
}

fn split(lines: &[String]) -> Outcome<(&[String], &str, &[String])> {
    let Some(at) = lines.iter().position(|line| line.contains(',')) else { return fail("crafting needs a line with the grid") };
    Ok((&lines[..at], &lines[at], &lines[at + 1..]))
}

/// As `craft`, with the nine slots of a crafting table the test script placed.
pub async fn craft_table(bot: &Client, lines: &[String]) -> Outcome<()> {
    let (take, lines) = way_to_take(lines);
    let (before, grid, after) = split(lines)?;
    say(bot, before).await?;
    let pos = wait_for_block(bot, BlockKind::CraftingTable).await?;
    let opened = open_empty(bot, pos).await?;
    fill_grid(bot, &opened, grid).await?;
    take_result(bot, &opened, take).await?;
    say(bot, after).await
}

/// A crafting table or a furnace opens empty, which `open_block` takes for "not open yet".
async fn open_empty(bot: &Client, pos: BlockPos) -> Outcome<ContainerHandleRef> {
    bot.block_interact(pos);
    for _ in 0..PATIENCE_TICKS {
        let opened = screen(bot)?;
        if opened.id() != 0 {
            return Ok(opened);
        }
        bot.wait_ticks(1).await;
    }
    fail("the block did not open")
}

/// `lines`: the station the test script placed (`furnace`, `blast_furnace`, `smoker`), what to smelt,
/// the fuel. Prints `CLIENT SMELT result <item> after <n> ticks`, or `CLIENT SMELT result nothing`
/// and what is left in the input and the fuel slot.
pub async fn smelt(bot: &Client, lines: &[String]) -> Outcome<()> {
    let [station, input, fuel] = lines else { return fail("smelt needs the station, the input and the fuel") };
    let block = match station.as_str() {
        "furnace" => BlockKind::Furnace,
        "blast_furnace" => BlockKind::BlastFurnace,
        "smoker" => BlockKind::Smoker,
        other => return fail(format!("{other} is no station")),
    };
    let pos = wait_for_block(bot, block).await?;
    let opened = open_empty(bot, pos).await?;
    put_one(bot, &opened, kind(input)?, FURNACE_INPUT).await?;
    put_one(bot, &opened, kind(fuel)?, FURNACE_FUEL).await?;
    for tick in 0..SMELT_TICKS {
        if let Some(result) = item_at(&opened, FURNACE_RESULT)? {
            println!("CLIENT SMELT result {result:?} after {tick} ticks");
            return Ok(());
        }
        bot.wait_ticks(1).await;
    }
    println!("CLIENT SMELT result nothing, input {:?}, fuel {:?}", item_at(&opened, FURNACE_INPUT)?, item_at(&opened, FURNACE_FUEL)?);
    Ok(())
}
