//! Builds the menus. `layout` is the single description of a menu: it is drawn from it and
//! clicks are resolved against it.

use pumpkin_plugin_api::{ItemStack, Player, Screen, TextComponent, gui::Gui};

use crate::{
    shop::{CURRENCY, OFFERS},
    state::{self, Menu},
};

pub const SCREEN: Screen = Screen::Generic9x3;
const PAGE_SIZE: usize = 9;
const PREVIOUS_SLOT: u32 = 18;
const NEXT_SLOT: u32 = 26;
const SUBJECT_SLOT: u32 = 4;
const CONFIRM_SLOT: u32 = 11;
const CANCEL_SLOT: u32 = 15;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Choose(usize),
    Page(usize),
    Confirm(usize),
    Back(usize),
    None,
}

pub struct Button {
    pub slot: u32,
    pub item: &'static str,
    pub count: u8,
    pub label: String,
    pub action: Action,
}

const fn page_of(offer: usize) -> usize {
    offer / PAGE_SIZE
}

const fn last_page() -> usize {
    OFFERS.len().saturating_sub(1) / PAGE_SIZE
}

fn button(slot: u32, item: &'static str, count: u8, label: impl Into<String>, action: Action) -> Button {
    Button { slot, item, count, label: label.into(), action }
}

pub fn layout(menu: Menu) -> Vec<Button> {
    match menu {
        Menu::Shop { page } => {
            let page = page.min(last_page());
            let offers = OFFERS.iter().enumerate().skip(page * PAGE_SIZE).take(PAGE_SIZE);
            let mut buttons: Vec<Button> = offers
                .zip(0u32..)
                .map(|((index, offer), slot)| {
                    let label = format!("Buy for {} emerald(s)", offer.price);
                    button(slot, offer.item, offer.count, label, Action::Choose(index))
                })
                .collect();
            if page > 0 {
                buttons.push(button(PREVIOUS_SLOT, "arrow", 1, "Previous page", Action::Page(page - 1)));
            }
            if page < last_page() {
                buttons.push(button(NEXT_SLOT, "arrow", 1, "Next page", Action::Page(page + 1)));
            }
            buttons
        }
        Menu::Confirm { offer: index } => match OFFERS.get(index) {
            Some(offer) => vec![
                button(SUBJECT_SLOT, offer.item, offer.count, format!("Costs {} emerald(s)", offer.price), Action::None),
                button(CONFIRM_SLOT, "lime_wool", 1, "Confirm", Action::Confirm(index)),
                button(CANCEL_SLOT, "red_wool", 1, "Cancel", Action::Back(page_of(index))),
            ],
            None => Vec::new(),
        },
        Menu::Busy => Vec::new(),
    }
}

// The server reports the key of a clicked item without the `minecraft:` namespace; accept both.
fn bare(item: &str) -> &str {
    item.strip_prefix("minecraft:").unwrap_or(item)
}

/// The action of the button in `slot`, but only when the clicked item is the one this menu put
/// there. A click sent for the previous menu arrives without an item and matches nothing.
pub fn action_at(menu: Menu, slot: i16, clicked_item: Option<&str>) -> Action {
    let Some(clicked_item) = clicked_item else { return Action::None };
    layout(menu)
        .into_iter()
        .find(|button| i64::from(button.slot) == i64::from(slot) && bare(button.item) == bare(clicked_item))
        .map_or(Action::None, |button| button.action)
}

fn title(menu: Menu) -> &'static str {
    match menu {
        Menu::Shop { .. } => "Shop",
        Menu::Confirm { .. } | Menu::Busy => "Confirm purchase",
    }
}

/// The server discards the stack on the player's cursor when a menu opens over it, for example
/// over the player's own inventory. Put it back into the inventory first.
async fn return_cursor_stack(player: &Player) {
    let inventory = player.get_inventory();
    let Some(carried) = inventory.get_cursor_item() else { return };
    inventory.set_cursor_item(None).await;
    inventory.give_item(carried, true).await;
    inventory.sync();
}

pub async fn open(player: &Player, menu: Menu) {
    return_cursor_stack(player).await;
    let gui = Gui::new(SCREEN, TextComponent::text(title(menu)));
    // A new menu lets players take items out and put items in. Switch both off here and keep
    // the click handler that cancels: with these flags alone a test client still lost items.
    gui.set_allow_grab_items(false).await;
    gui.set_allow_put_items(false).await;
    for button in layout(menu) {
        let stack = ItemStack::new(button.item, button.count);
        stack.set_custom_name(Some(TextComponent::text(&button.label))).await;
        gui.set_item(button.slot, stack).await;
    }
    // Record the menu before it opens: opening over another screen fires that screen's close
    // event first, and the close handler must find the new record already marked.
    state::opening(state::key(player), menu, player.has_open_inventory());
    player.open_gui(gui).await;
}

pub const fn currency_name() -> &'static str {
    CURRENCY
}
