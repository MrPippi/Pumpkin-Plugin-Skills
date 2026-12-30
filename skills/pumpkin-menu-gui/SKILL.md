---
name: pumpkin-menu-gui
description: "在 Pumpkin（Rust 寫的 Minecraft 伺服器）插件裡用箱子介面做按鈕選單：分頁、確認對話框、商店；只處理自己開的選單、按鈕拿不走、切換選單與連點不會誤買或重複扣款。Use when a Pumpkin plugin needs a chest menu with clickable buttons (shop, paged list, confirmation dialog), when menu items can be taken out, when clicks in a menu affect chests or other menus, or when a purchase fires twice. Uses Gui, open_gui and InventoryClickEvent of pumpkin-plugin-api. Not for menus that store player items and not for Paper/Spigot/Bukkit."
---

# Pumpkin Menu GUI

## Purpose

Build chest menus whose slots are buttons, without the three usual holes: buttons that can be taken,
a click handler that also fires for chests and other menus, and actions that run twice or on the
wrong menu. The project in `assets/template/` is a shop with pages and a confirmation dialog. It is
compiled, loaded into the pinned server release, and played by a test client that buys, tries to pull
the buttons out and clicks faster than the menus switch. Copy its structure instead of starting from
an API listing: most of the rules below cannot be seen from the type signatures.

## Triggers

- 箱子選單、GUI 選單、商店選單、分頁選單、確認視窗 / chest menu, inventory GUI, shop menu, paged menu, confirmation dialog
- 選單按鈕被拿走、物品被刷 / menu buttons can be taken, item duplication through a menu
- 點箱子也觸發選單、選單互相干擾 / clicks in chests trigger the menu, menus interfere
- 重複扣款、連點買兩次 / purchase runs twice, double click
- `Gui`, `open_gui`, `InventoryClickEvent`, `InventoryCloseEvent`, `set_allow_grab_items`

## When not to use

- Menus where players deposit or withdraw their own items (backpacks, trade windows, storage): every
  rule here assumes that nothing ever moves in or out. Item-holding menus need slot-level accounting
  that this skill does not cover.
- Bedrock forms (`open_form`) and Java dialogs: different APIs.
- The plugin does not build or load yet: set the project up first.
- Paper, Spigot, Bukkit: no shared API.

## Versions

| Item | Value |
|---|---|
| Server | Pumpkin 0.3.1 (release `0.3.1+26.4.1-26.70`) |
| API crate | `pumpkin-plugin-api = "=0.3.0"` (MIT OR Apache-2.0) |
| Compilation target | `wasm32-wasip3` |
| Toolchain | Rust 1.97 or newer, stable channel |

## Inputs

| Input | Goes to | Rules |
|---|---|---|
| Menus and their buttons | `Menu` in `src/state.rs`, `layout` in `src/menus.rs` | One `Menu` variant per screen. `layout` is the only place that says which item sits in which slot and what it does. |
| Opening command and permission | `src/lib.rs`, `PERMISSION` in `src/shop.rs` | The node is `<plugin name>:<anything>`, registered with a default; the command is registered with that node. |
| What a button does | `src/handlers.rs`, `src/shop.rs` | Anything that spends or grants goes through one function that rechecks everything. |

## What the server does

Read from the 0.3.1 server and confirmed with a test client unless marked.

| Behaviour | Consequence |
|---|---|
| A new `Gui` allows taking items out and putting items in. A test client took the item out of a menu left at the defaults. | Call `set_allow_grab_items(false)` and `set_allow_put_items(false)` before opening, and cancel every click. With both, the client could neither take a button nor insert an emerald. With the flags but without cancelling, the client's emeralds were gone after the attempt (where they went was not investigated). With cancelling but without the flags, the same attempts failed; the flags stay as the protection that does not depend on a handler running. |
| `open_gui` consumes the `Gui`; the two flags are read at that moment. | Set flags and items first, then open. Build a new `Gui` for every open. |
| `InventoryClickEvent` has `window_type` but no title and no menu id. | The plugin must remember which player has which of its menus open. Checking only the window size hijacks every chest and every other plugin's menu of that size. |
| Opening a menu while another screen is open fires that screen's `InventoryCloseEvent` first, inside `open_gui`. | A close handler that simply deletes the player's record deletes the record of the menu being opened. |
| `open_gui` does not fire `InventoryOpenEvent` (source only). | Record the menu yourself, before the call. |
| Opening a menu while the player holds a stack on the cursor discards the stack, also with a menu left at the defaults. Closing the player's own inventory instead returns it. | Return the cursor stack before `open_gui`. |
| Mouse buttons and keys all arrive at the click handler. Measured `click_type` values: `Left`, `Right`, `ShiftLeft`, `ShiftRight`, `Middle`, `Drop`, `ControlDrop`, `NumberKey`; the off hand key is `NumberKey` with `hotbar_button` 40. | A button that spends or grants acts on `Left` and `Right` only. Cancel the others like any click. |
| A drag arrives as click events too: the start on slot -999, then each slot it crosses as `Right` (for a left and a right drag), with the dragged stack in `cursor`. A drag across the confirm button bought the offer when only `click_type` was checked. On an ordinary click `cursor` holds air with count 0, not `None`. | Do not spend while `cursor` holds a count above 0. |
| `InventoryDragEvent` did not arrive while the click handler cancelled those clicks; in a temporary variant that did not cancel them it arrived. | Do not rely on the drag handler for buttons; keep it as a second safeguard. |
| Inside spawn protection (default radius 16) a player who is not an operator cannot open a chest: the server answers `<name> is under spawn protection` in the chat. A menu opened with `open_gui` is not affected. | When testing that the plugin leaves ordinary chests alone, place the chest away from spawn or set `spawn_protection = 0` at the top of `pumpkin.toml`. |
| Disconnecting with a menu open fires `InventoryCloseEvent` before the player leaves. | The close handler already removes the record; the `PlayerLeaveEvent` handler is a second safeguard. |
| A click sent for the previous menu still fires the event, with `clicked_item` empty; the server then drops it. | Never act on the slot number alone. Act only when the clicked item is the one the current menu put in that slot. |
| Only a handler registered as blocking can change an event; `set` fails otherwise. | Register click and drag handlers with `blocking = true`. |
| A clicked item reports its key without namespace (`arrow`, not `minecraft:arrow`). `ItemStack::new` accepts both and silently makes air from an unknown key. `Inventory::count_item` matches only the bare key; `remove_by_id` accepts both. | Write item ids bare, and compare bare. A namespaced id made every purchase fail with "cannot afford" in the template's first run. |
| A permission node that does not start with `<plugin name>:` fails the load: `Permission my-menu:shop must use the plugin's namespace (other-name)`. | Build the node from the package name, as the template does, so a rename cannot break it. |
| A plugin that registered a command is not fully unloaded: the server logs `registered commands, keeping its library loaded`. | Do not design around hot reload; restart the server after replacing the file. |

## Structure of the template

```
src/lib.rs        registration: permission, four event handlers, the /shop command
src/state.rs      which player has which menu open
src/menus.rs      layout of each menu, click resolution, opening
src/handlers.rs   click, drag, close, leave, command
src/shop.rs       example offers and payment (replace with your own)
```

### One record per player

```rust
struct OpenMenu {
    menu: Menu,
    /// The close event of the screen this menu replaced has not arrived yet.
    replacing: bool,
}

static OPEN: Mutex<BTreeMap<PlayerKey, OpenMenu>> = Mutex::new(BTreeMap::new());

// Never held across an `.await`.
fn table() -> MutexGuard<'static, BTreeMap<PlayerKey, OpenMenu>> {
    OPEN.lock().unwrap_or_else(PoisonError::into_inner)
}
```

Handlers are separate values registered with the server, so the table is a `static`. Events for other
players run between the awaits of a handler: take the lock, read or change, release, then await.

### Opening

```rust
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
```

The server discards a stack the player is holding on the cursor when a menu opens over it, so `open`
first puts it back. This matters for a menu opened by something other than the player's own command,
such as a timer or a world event, which can arrive while the player is moving items.

```rust
async fn return_cursor_stack(player: &Player) {
    let inventory = player.get_inventory();
    let Some(carried) = inventory.get_cursor_item() else { return };
    inventory.set_cursor_item(None).await;
    inventory.give_item(carried, true).await;
    inventory.sync();
}
```

The close handler then tells the two closes apart:

```rust
pub fn closed(key: PlayerKey) {
    let mut table = table();
    match table.get_mut(&key) {
        // The close belongs to the screen that was replaced; the record is of the new menu.
        Some(open) if open.replacing => open.replacing = false,
        _ => {
            table.remove(&key);
        }
    }
}
```

### Clicks

One click handler serves every menu. Its order matters: not ours, return untouched; ours, cancel
first; then resolve the button; then act.

```rust
        let Ok(click) = event.get() else { return };
        let key = state::key(&click.player);
        // Not one of this plugin's menus: a chest, or another plugin's menu. Leave it alone.
        let Some(menu) = state::current(key) else { return };

        // Every click while the menu is open is cancelled, the player's own slots included.
        if event.update(|click| click.cancelled = true).is_err() {
            tracing::error!("the click handler is not registered as blocking and cannot cancel");
            return;
        }
```

A button is the pair of slot and item, so a click that was meant for the previous menu resolves to
nothing:

```rust
pub fn action_at(menu: Menu, slot: i16, clicked_item: Option<&str>) -> Action {
    let Some(clicked_item) = clicked_item else { return Action::None };
    layout(menu)
        .into_iter()
        .find(|button| i64::from(button.slot) == i64::from(slot) && bare(button.item) == bare(clicked_item))
        .map_or(Action::None, |button| button.action)
}
```

Two different menus must not put the same item with different meanings in the same slot; the stale
click check cannot tell those apart.

### Actions that spend or grant

Claim the menu before the first await, so a second click cannot start the same action again. In the
test the server delivered two fast clicks one after the other and the purchase ran once even without
the claim, so this is a safeguard that the tests do not prove necessary; keep it, because it costs
one line and the alternative is a double charge:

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

`ClickType` is `pumpkin_plugin_api::host::common::ClickType`.

Then recheck everything at that moment. What the menu showed when it opened proves nothing.

```rust
    if storage.count_item(CURRENCY) < offer.price {
        return Err("You cannot afford that.");
    }
    // The removal is the real payment check: give back what was taken when it falls short.
    let missing = storage.remove_by_id(CURRENCY.to_string(), offer.price).await;
    if missing > 0 {
        refund(player, offer.price - missing).await;
        return Err("You cannot afford that.");
    }
```

The permission is rechecked the same way (`has_permission` at purchase time, not only on the command).

### Cleaning up

Remove the record on `InventoryCloseEvent`, on `PlayerLeaveEvent`, and clear the table in `on_unload`.
A record that outlives its menu cancels that player's clicks in every chest.

## Checklist for a new menu

1. Add a `Menu` variant and its buttons to `layout`. Nothing else describes the menu.
2. Open it only through `menus::open`.
3. Give every spending or granting button the plain-click check, a `claim` and a recheck.
4. Do not add a second click handler, and do not compare `window_type` to decide whether a menu is yours.
5. Test by hand what the automated client does: buy; buy with nothing; buy with a full inventory;
   shift-click, drag across, drop-key, number-key and off-hand-key the spending buttons (nothing may
   be spent) and left- and right-click them (it must);
   put your own item into the menu; click an offer and immediately click where the confirm button
   will be; double-click confirm; then open a normal chest and move items.

## Verification status

| Behaviour | Status |
|---|---|
| Template compiles, loads, `/shop` opens the menu | compiled and run on the server |
| Buying, refusal without emeralds, paging forward and back | played by the test client |
| Buttons cannot be taken, nothing can be inserted (left click, shift click) | played by the test client |
| A click sent for the previous menu is ignored (fails when buttons are matched by slot only) | played by the test client |
| A double click on confirm buys once | played by the test client; also passes without `claim` |
| Chests still work after the menu was used | played by the test client |
| A menu left at the defaults can be robbed | played by the test client (negative control) |
| Number-key swap, drop key, double-click collect on a button that does nothing: nothing leaves the menu or the inventory | played by the test client; the same clicks move items in a menu left at the defaults |
| A drag with a held stack over empty menu slots leaves the stack on the cursor | played by the test client; the stack was put on the cursor by separate test code, and was lost in a menu left at the defaults |
| Drop key, control + drop, number key, off hand key, shift click (left, right) and middle click on the confirm button do not buy; a left or right click does | played by the test client |
| A left or right drag with a held stack across the confirm button does not buy | played by the test client; both bought without the `cursor` check |
| The off hand key on a button that does nothing puts nothing into the off hand | played by the test client; it takes the item out of a menu left at the defaults |
| A stack on the cursor survives a menu opening over it | played by the test client; lost in a menu that does not return it (negative control) |
| Full inventory, or room for only part of the stack: refused, payment kept, nothing dropped | played by the test client. Without the `has_space_for` check the payment is taken and the item dropped at the player's feet |
| Permission revoked while the menu is open: refused, emeralds kept | played by the test client, revoked with `set_permission` by separate test code; fails without the recheck |
| Record removed when the player disconnects with the menu open | played by the test client; also passes without the leave handler, fails without both it and the close handler |
| Bedrock: `/shop` opens a container window with the template's items in their slots | played by a headless Bedrock client (join, chat, commands, received screen packets); menu clicks, blocks, movement not run |
| Clicking, dragging or taking items as a Bedrock player | not run |
