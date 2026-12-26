//! Test fixture: `/probe <group> <action>` makes one API call and answers what the server reports.
//! It exists for what the skill templates have no command for. It is no negative control: it must load.
mod actions;

use actions::Act;
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{Command, CommandNode},
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

/// The words after `/probe`, and what each of them does.
const COMMANDS: &[(&str, &[(&str, Act)])] = &[
    ("effect", &[("add", Act::EffectAdd), ("remove", Act::EffectRemove), ("has", Act::EffectHas)]),
    ("fly", &[("on", Act::Fly(true)), ("off", Act::Fly(false)), ("allow", Act::AllowFlight(true)), ("deny", Act::AllowFlight(false)), ("show", Act::Abilities)]),
    ("team", &[("create", Act::TeamCreate), ("join", Act::TeamJoin), ("update", Act::TeamUpdate), ("leave", Act::TeamLeave), ("remove", Act::TeamRemove), ("show", Act::TeamShow)]),
    ("tab", &[("header", Act::TabHeader), ("name", Act::TabName(true)), ("unname", Act::TabName(false))]),
    ("go", &[("nether", Act::GoNether), ("overworld", Act::GoOverworld), ("wall", Act::GoWall), ("where", Act::Where)]),
    ("vital", &[("damage", Act::Damage), ("heal", Act::Heal), ("overheal", Act::Overheal), ("food", Act::Food), ("level", Act::Level), ("show", Act::Vitals)]),
    ("board", &[("create", Act::BoardCreate), ("duplicate", Act::BoardDuplicate), ("missing", Act::BoardMissing), ("slots", Act::BoardSlots), ("show", Act::BoardShow), ("count", Act::Count)]),
];

struct StateProbe;

impl Plugin for StateProbe {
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
            description: "Use /probe".to_string(),
            default: PermissionDefault::Allow,
            children: Vec::new(),
        })?;
        let mut probe = Command::new(&["probe".to_string()], "Make one API call and report it");
        for (group, actions) in COMMANDS {
            let mut node = CommandNode::literal(group);
            for (word, act) in *actions {
                node = node.then(CommandNode::literal(word).execute(*act));
            }
            probe = probe.then(node);
        }
        context.register_command(probe, USE.to_string()).await;
        tracing::info!("{} loaded", env!("CARGO_PKG_NAME"));
        Ok(())
    }
}

register_plugin!(StateProbe);
