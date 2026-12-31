use pumpkin_plugin_api::{
    Server, TextComponent,
    events::{EventHandler, EventRef, PlayerInteractEntityEvent, PlayerLeaveEvent},
    host::event::EntityInteractionAction,
};

use crate::pet;

/// Right-clicking a pet makes it wait. One right click can arrive as two events that look the same,
/// one for each hand: set a state here, never toggle one.
pub struct Wait;

impl EventHandler<PlayerInteractEntityEvent> for Wait {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerInteractEntityEvent>) {
        let Ok(click) = event.get() else { return };
        if matches!(click.action, EntityInteractionAction::Attack) {
            return;
        }
        let Some(entity) = click.player.get_world().get_entity_by_id(click.entity_id) else { return };
        let Some(owner) = pet::owner(&entity).await else { return };
        // Nobody feeds, leashes or saddles a pet.
        if event.update(|click| click.cancelled = true).is_err() {
            tracing::error!("the click handler is not registered as blocking and cannot cancel");
        }
        let answer = if owner == click.player.get_id().to_string() {
            if let Some(pet) = entity.as_mob() {
                pet.set_ai_disabled(true);
            }
            "Your pet waits here. /pet calls it."
        } else {
            "This is not your pet."
        };
        // Above the hotbar, where the second one replaces the first
        click.player.show_actionbar(TextComponent::text(answer));
    }
}

/// Without its owner nobody steers the pet, and after a restart it would wander off: it waits.
pub struct OwnerLeft;

impl EventHandler<PlayerLeaveEvent> for OwnerLeft {
    async fn handle(&self, _server: Server, event: EventRef<'_, PlayerLeaveEvent>) {
        let Ok(leave) = event.get() else { return };
        for pet in pet::near(&leave.player).await {
            pet.set_ai_disabled(true);
        }
    }
}
