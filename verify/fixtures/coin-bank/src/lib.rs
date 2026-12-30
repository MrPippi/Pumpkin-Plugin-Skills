//! Test fixture for the evaluation task `bread-shop`: the plugin that holds the coins. It answers
//! `take <amount> <player>` with `ok <coins left>` or `no`. `/bank-give <n>` gives the player who
//! runs it coins, `/bank-break` makes the next message crash it. It is no negative control.
use std::{
    collections::HashMap,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
};

use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs},
    command_wit::Number,
    commands::CommandHandler,
    host::ipc::{IpcMessage, PluginId},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");
const AMOUNT: &str = "amount";

static BROKEN: AtomicBool = AtomicBool::new(false);
static COINS: Mutex<Option<HashMap<String, i64>>> = Mutex::new(None);

/// Adds `by` to the player's coins and returns the new number, or `None` when it would be below 0.
fn change(player: &str, by: i64) -> Option<i64> {
    let mut all = COINS.lock().unwrap_or_else(PoisonError::into_inner);
    let coins = all.get_or_insert_with(HashMap::new).entry(player.to_string()).or_insert(0);
    *coins = Some(*coins + by).filter(|new| *new >= 0)?;
    Some(*coins)
}

struct Give;

impl CommandHandler for Give {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let (Some(player), Arg::Num(Ok(Number::Int32(amount)))) = (sender.as_player(), args.get_value(AMOUNT)) else { return Ok(0) };
        let coins = change(&player.get_name(), i64::from(amount)).unwrap_or(0);
        sender.send_message(TextComponent::text(&format!("bank: {coins} coins")));
        Ok(1)
    }
}

struct Break;

impl CommandHandler for Break {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        BROKEN.store(true, Ordering::Relaxed);
        sender.send_message(TextComponent::text("bank: will break"));
        Ok(1)
    }
}

struct CoinBank;

impl Plugin for CoinBank {
    fn new() -> Self {
        Self
    }

    fn metadata(&self) -> PluginMetadata {
        PluginMetadata {
            name: env!("CARGO_PKG_NAME").into(),
            version: env!("CARGO_PKG_VERSION").into(),
            authors: Vec::new(),
            description: env!("CARGO_PKG_DESCRIPTION").into(),
            dependencies: Vec::new(),
            permissions: Vec::new(),
        }
    }

    async fn on_load(&self, context: Context) -> Result<()> {
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use the bank's test commands".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let amount = CommandNode::argument(AMOUNT, &ArgumentType::Integer((Some(1), Some(1000)))).execute(Give);
        context.register_command(Command::new(&["bank-give".to_string()], "Get coins").then(amount), USE.to_string()).await;
        context.register_command(Command::new(&["bank-break".to_string()], "Crash on the next message").execute(Break), USE.to_string()).await;
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    async fn handle_ipc_message(&self, sender: PluginId, message: IpcMessage) -> Result<IpcMessage, String> {
        assert!(!BROKEN.load(Ordering::Relaxed), "the bank breaks");
        let text = String::from_utf8_lossy(&message);
        tracing::info!("asked by {sender}: {text}");
        let request = text.strip_prefix("take ").and_then(|rest| rest.split_once(' '));
        let Some((Ok(amount), player)) = request.map(|(amount, player)| (amount.parse::<u32>(), player)) else {
            return Err("expected: take <amount> <player>".to_string());
        };
        Ok(change(player, -i64::from(amount)).map_or("no".to_string(), |left| format!("ok {left}")).into_bytes())
    }
}

register_plugin!(CoinBank);
