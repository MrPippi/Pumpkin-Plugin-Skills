# Pumpkin Menu GUI: Examples

## Example 1: Add a "sell" menu next to the shop

Request: "Players should also be able to sell wheat for emeralds from a menu."

1. Add the screen to `Menu` in `src/state.rs`. `Busy` stays: it is what a claimed menu turns into.

```rust
pub enum Menu {
    Shop { page: usize },
    Confirm { offer: usize },
    /// A purchase is running; clicks are cancelled and nothing else happens.
    Busy,
}
```

   becomes the same enum with one more variant, `Sell`.

2. Describe its buttons in `layout` in `src/menus.rs`, next to the existing arms, and add an `Action`
   for the new button. Use a slot and item pair that no other menu uses with a different meaning:
   the confirm button of the dialog is lime wool in slot 11, so do not put lime wool in slot 11 of
   `Sell` unless it also means "confirm".

3. Handle the action in the one click handler in `src/handlers.rs`, with the same steps as a
   purchase: accept only a plain click, claim, then recheck.

```rust
            Action::Confirm(offer) => {
                // Only a plain mouse click spends. The drop key, a number key and a shift click
                // on the button arrive here too, and so does a drag that only crosses it, as a
                // right click with the dragged stack on the cursor. All of them stay cancelled.
                let holding = match &click.cursor {
                    Some(stack) => stack.get_count().await > 0,
                    None => false,
                };
                if holding || !matches!(click.click_type, ClickType::Left | ClickType::Right) {
                    return;
                }
                // Only the first click on the button gets past this line.
                if !state::claim(key, menu) {
                    return;
                }
```

   The sell function removes the wheat with `remove_by_id` and treats the returned shortfall as the
   real check, exactly as `buy` does with emeralds. Item ids are bare: `"wheat"`, not
   `"minecraft:wheat"`.

4. Open it through `menus::open(&player, Menu::Sell)`, from a second command or from a button of the
   shop. Do not register another `InventoryClickEvent` handler for it.

## Example 2: "My menu handler breaks every chest on the server"

Request: "Since I added my menu plugin, nobody can take items out of 3-row chests."

The handler decides by window size:

```rust,bad
impl EventHandler<InventoryClickEvent> for Clicks {
    async fn handle(&self, _server: Server, event: EventRef<'_, InventoryClickEvent>) {
        let Ok(click) = event.get() else { return };
        // Wrong: every 9x3 chest and every other plugin's 9x3 menu matches too.
        if click.window_type == Some(Screen::Generic9x3) {
            let _ = event.update(|click| click.cancelled = true);
        }
    }
}
```

The event carries no title and no menu id, so the window type cannot identify a menu. Replace the
test with the plugin's own record of who has which menu open:

```rust
        let Ok(click) = event.get() else { return };
        let key = state::key(&click.player);
        // Not one of this plugin's menus: a chest, or another plugin's menu. Leave it alone.
        let Some(menu) = state::current(key) else { return };
```

Then make sure the record cannot outlive the menu: it is written in `menus::open`, removed on
`InventoryCloseEvent` and `PlayerLeaveEvent`, and the table is cleared in `on_unload`.

## Example 3: "Players sometimes pay without clicking confirm"

Request: "With lag, clicking an offer twice buys it immediately."

The second click was sent while the shop page was still on the player's screen, and it arrives after
the confirmation dialog replaced it. A handler that acts on the slot number alone treats it as a
click on whatever the new menu has in that slot.

The server marks such a click: its `clicked_item` is empty. The template resolves a button only when
slot and item both match, so the late click resolves to no action:

```rust
pub fn action_at(menu: Menu, slot: i16, clicked_item: Option<&str>) -> Action {
    let Some(clicked_item) = clicked_item else { return Action::None };
    layout(menu)
        .into_iter()
        .find(|button| i64::from(button.slot) == i64::from(slot) && bare(button.item) == bare(clicked_item))
        .map_or(Action::None, |button| button.action)
}
```

A real double click on the confirm button is a different case, handled by `state::claim`: the first
click turns the menu into `Busy`, the second finds no confirm button to press.

## Example 4: A menu that only shows information

Request: "A read-only stats menu, no buttons that do anything."

Everything still applies: without `set_allow_grab_items(false)` and `set_allow_put_items(false)` the
display items can be taken, and without a record the plugin cannot cancel clicks in its own menu
without cancelling them in chests. Give every display item `Action::None`:

```rust
                button(SUBJECT_SLOT, offer.item, offer.count, format!("Costs {} emerald(s)", offer.price), Action::None),
```

`claim` and the recheck are the only parts a read-only menu does not need.
