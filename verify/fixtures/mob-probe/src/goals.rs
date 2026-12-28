//! Custom goals. Each callback is logged once per change, so the log shows the order of the calls.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use pumpkin_plugin_api::{Server, ai::AiGoal, host::world::Entity};

/// Whether `Errand` wants to run: `/mob errand` and `/mob rest`.
pub static WANTED: AtomicBool = AtomicBool::new(false);
pub static TICKS: AtomicU32 = AtomicU32::new(0);
pub static ASKED: AtomicU32 = AtomicU32::new(0);
pub static STARTS: AtomicU32 = AtomicU32::new(0);
pub static STOPS: AtomicU32 = AtomicU32::new(0);

/// Walks six blocks to the east of where it started, for as long as it is wanted.
pub struct Errand;

impl AiGoal for Errand {
    async fn can_start(&self, _server: Server, _entity: Entity) -> bool {
        ASKED.fetch_add(1, Ordering::Relaxed);
        WANTED.load(Ordering::Relaxed)
    }

    async fn should_continue(&self, _server: Server, _entity: Entity) -> bool {
        WANTED.load(Ordering::Relaxed)
    }

    async fn start(&self, _server: Server, entity: Entity) {
        STARTS.fetch_add(1, Ordering::Relaxed);
        let (x, y, z) = entity.get_position();
        let walking = entity.as_mob().map(|mob| mob.navigate_to_pos((x + 6.0, y, z), 1.0));
        tracing::info!("goal start: navigate {walking:?}");
    }

    async fn tick(&self, _server: Server, _entity: Entity) {
        TICKS.fetch_add(1, Ordering::Relaxed);
    }

    async fn stop(&self, _server: Server, _entity: Entity) {
        STOPS.fetch_add(1, Ordering::Relaxed);
        tracing::info!("goal stop after {} ticks", TICKS.load(Ordering::Relaxed));
    }
}
