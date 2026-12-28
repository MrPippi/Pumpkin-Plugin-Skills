//! Test fixture: `/probe <group> <action>` makes one API call and answers what the server reports.
//! It exists for what the skill templates have no command for. It is no negative control: it must load.
mod actions;
mod fx;

use actions::Act;
use fx::Fx;
use pumpkin_plugin_api::{
    Context, Plugin, PluginMetadata, Result,
    command::{Command, CommandNode},
    host::status_effect::StatusEffectType,
    permission::{Permission, PermissionDefault},
    register_plugin,
};

const USE: &str = concat!(env!("CARGO_PKG_NAME"), ":use");

/// The words after `/probe`, and what each of them does.
const COMMANDS: &[(&str, &[(&str, Act)])] = &[
    (
        "effect",
        &[
            ("add", Act::EffectAdd),
            ("remove", Act::EffectRemove),
            ("has", Act::EffectHas),
            // Name, amplifier (0 is level I), ticks
            ("night", Act::EffectGive(StatusEffectType::NightVision, 0, 2400)),
            ("strength", Act::EffectGive(StatusEffectType::Strength, 2, 2400)),
            ("poison", Act::EffectGive(StatusEffectType::Poison, 1, 2400)),
            ("harm", Act::EffectGive(StatusEffectType::InstantDamage, 0, 1)),
            ("mend", Act::EffectGive(StatusEffectType::InstantHealth, 0, 1)),
            ("unnight", Act::EffectTake(StatusEffectType::NightVision)),
            ("unstrength", Act::EffectTake(StatusEffectType::Strength)),
            ("unpoison", Act::EffectTake(StatusEffectType::Poison)),
            ("show", Act::EffectShow),
        ],
    ),
    (
        "fx",
        &[
            ("ding", Act::Fx(Fx::Ding)),
            ("dingat", Act::Fx(Fx::DingAt)),
            ("bell", Act::Fx(Fx::Bell)),
            ("bellfar", Act::Fx(Fx::BellFar)),
            ("custom", Act::Fx(Fx::Custom)),
            ("worldcustom", Act::Fx(Fx::WorldCustom)),
            ("stop", Act::Fx(Fx::Stop)),
            ("stopone", Act::Fx(Fx::StopOne)),
            ("stopcustom", Act::Fx(Fx::StopCustom)),
            ("stopall", Act::Fx(Fx::StopAll)),
            ("spark", Act::Fx(Fx::Spark)),
            ("ring", Act::Fx(Fx::Ring)),
            ("ringfar", Act::Fx(Fx::RingFar)),
            ("ringnone", Act::Fx(Fx::RingNone)),
            ("dust", Act::Fx(Fx::Dust)),
            ("raw", Act::Fx(Fx::Raw)),
            ("dustraw", Act::Fx(Fx::DustRaw)),
            ("seed", Act::Fx(Fx::Seed)),
            ("entity", Act::Fx(Fx::EntitySound)),
            ("sounds", Act::Fx(Fx::Sounds)),
        ],
    ),
    ("menu", &[("deny", Act::DenyShop), ("restore", Act::RestoreShop)]),
    ("hand", &[("cursor", Act::CursorGive), ("held", Act::CursorShow), ("off", Act::OffHand)]),
    ("fly", &[("on", Act::Fly(true)), ("off", Act::Fly(false)), ("allow", Act::AllowFlight(true)), ("deny", Act::AllowFlight(false)), ("show", Act::Abilities)]),
    ("team", &[("create", Act::TeamCreate), ("join", Act::TeamJoin), ("update", Act::TeamUpdate), ("leave", Act::TeamLeave), ("remove", Act::TeamRemove), ("show", Act::TeamShow)]),
    ("tab", &[("header", Act::TabHeader), ("name", Act::TabName(true)), ("unname", Act::TabName(false))]),
    ("go", &[("nether", Act::GoNether), ("overworld", Act::GoOverworld), ("end", Act::GoEnd), ("wall", Act::GoWall), ("where", Act::Where)]),
    ("vital", &[("damage", Act::Damage), ("heal", Act::Heal), ("overheal", Act::Overheal), ("food", Act::Food), ("level", Act::Level), ("show", Act::Vitals)]),
    ("board", &[("create", Act::BoardCreate), ("duplicate", Act::BoardDuplicate), ("missing", Act::BoardMissing), ("slots", Act::BoardSlots), ("sidebar", Act::BoardSidebar), ("show", Act::BoardShow), ("count", Act::Count)]),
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
