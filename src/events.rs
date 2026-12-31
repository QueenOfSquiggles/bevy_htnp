use bevy::{ecs::{entity::Entity, event::EntityEvent, observer::On}, prelude::{Commands}};

use crate::prelude::{HtnAgentCurrentTask, HtnAgentPlan, HtnAgentState};

#[derive(EntityEvent)]
pub struct HtnPlanInvalidated(Entity);

pub fn observer_handle_invalidated_plan(
    trigger: On<HtnPlanInvalidated>,
    mut commands: Commands,
) {
    commands
        .entity(trigger.event_target())
        .remove::<(HtnAgentCurrentTask, HtnAgentState, HtnAgentPlan)>();
}
