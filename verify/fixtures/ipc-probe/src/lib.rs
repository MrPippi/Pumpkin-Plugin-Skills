//! Test fixture: `/ipc <word>` sends one message and prints what came back. `/say-to <plugin> <text>`
//! sends any text to any plugin. It is no negative control: it must load.
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result, Server, TextComponent,
    command::{Arg, ArgumentType, Command, CommandError, CommandNode, CommandSender, ConsumedArgs, StringType},
    commands::CommandHandler,
    events::{EventHandler, EventPriority, EventRef, PlayerChatEvent},
    host::ipc::{IpcMessage, PluginId, send_ipc_message},
    permission::{Permission, PermissionDefault},
    register_plugin, scheduler,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");
const PEER: &str = "ipc-peer";
const WORDS: &[&str] = &["who", "no", "back", "large", "many", "total", "panic", "self", "nobody", "case"];
const LARGE: usize = 5_000_000;
const MANY: u32 = 20;

fn readable(answer: std::result::Result<std::result::Result<Vec<u8>, String>, ()>) -> String {
    match answer {
        Ok(Ok(bytes)) => format!("answer {:?}", String::from_utf8_lossy(&bytes)),
        Ok(Err(error)) => format!("refused {error:?}"),
        Err(()) => "no such plugin".to_string(),
    }
}

async fn ask(plugin: &str, message: Vec<u8>) -> String {
    readable(send_ipc_message(plugin.to_string(), message).await)
}

struct Send(&'static str);

impl CommandHandler for Send {
    async fn handle(&self, sender: CommandSender, _server: Server, _args: ConsumedArgs) -> Result<i32, CommandError> {
        let answer = match self.0 {
            "large" => ask(PEER, vec![b'x'; LARGE]).await,
            "self" => ask(env!("CARGO_PKG_NAME"), Vec::new()).await,
            "nobody" => ask("nobody", Vec::new()).await,
            "case" => ask("IPC-Peer", b"who".to_vec()).await,
            // All in the same tick
            "many" => {
                for _ in 0..MANY {
                    scheduler::schedule_delayed_task(1, |_| async {
                        ask(PEER, b"count".to_vec()).await;
                    });
                }
                "sent".to_string()
            }
            word => ask(PEER, word.as_bytes().to_vec()).await,
        };
        sender.send_message(TextComponent::text(&format!("ipc {}: {answer}", self.0)));
        Ok(1)
    }
}

struct SayTo;

impl CommandHandler for SayTo {
    async fn handle(&self, sender: CommandSender, _server: Server, args: ConsumedArgs) -> Result<i32, CommandError> {
        let (Arg::Simple(plugin), Arg::Simple(text)) = (args.get_value("plugin"), args.get_value("text")) else { return Ok(0) };
        let answer = ask(&plugin, text.clone().into_bytes()).await;
        sender.send_message(TextComponent::text(&format!("{plugin} to {text:?}: {answer}")));
        Ok(1)
    }
}

/// Asks the peer from a handler the server waits for, when somebody says "ask".
struct AskOnChat;

impl EventHandler<PlayerChatEvent> for AskOnChat {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerChatEvent>) {
        let Ok(chat) = event.get() else { return };
        if chat.message == "ask" {
            let answer = ask(PEER, b"who".to_vec()).await;
            let _ = event.update(|chat| chat.message = format!("asked: {answer}"));
        }
    }
}

struct IpcProbe;

impl Plugin for IpcProbe {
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
        context.register_event_handler::<PlayerChatEvent, _>(AskOnChat, EventPriority::Normal, true);
        context.register_permission(&Permission {
            node: USE.to_string(),
            description: "Use /ipc".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let mut command = Command::new(&["ipc".to_string()], "Talk to another plugin");
        for word in WORDS {
            command = command.then(CommandNode::literal(word).execute(Send(word)));
        }
        context.register_command(command, USE.to_string()).await;
        let text = CommandNode::argument("text", &ArgumentType::String(StringType::Greedy)).execute(SayTo);
        let plugin = CommandNode::argument("plugin", &ArgumentType::String(StringType::SingleWord)).then(text);
        context.register_command(Command::new(&["say-to".to_string()], "Send a text to a plugin").then(plugin), USE.to_string()).await;

        // Whether the peer is there already depends on the order in which the plugins load
        tracing::info!("while loading: {}", ask(PEER, b"who".to_vec()).await);
        tracing::info!("{} {} loaded", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        Ok(())
    }

    async fn handle_ipc_message(&self, _sender: PluginId, message: IpcMessage) -> Result<IpcMessage, String> {
        Ok(message)
    }
}

register_plugin!(IpcProbe);
