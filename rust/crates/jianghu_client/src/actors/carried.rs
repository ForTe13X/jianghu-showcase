//! One carried assembly per eligible resident. A change replaces the whole
//! subtree so a pending glTF scene can never attach to the next article.
use crate::chargen_v2::PreservedActorPropChild;
use bevy::{ecs::query::QueryFilter, prelude::*};
use jianghu_sim::CarriedPropKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Article {
    Goods(CarriedPropKind),
    Umbrella,
}

#[derive(Component, Default)]
pub(crate) struct CarrySlot {
    shown: Option<(Article, Entity)>,
}

impl CarrySlot {
    pub(crate) fn clear(&mut self, commands: &mut Commands) {
        if let Some((_, entity)) = self.shown.take()
            && let Ok(mut old) = commands.get_entity(entity)
        {
            old.try_despawn();
        }
    }

    /// Keep the entity while the same article is in use. The owner supplies
    /// the live socket on the first frame as well as subsequent frames.
    pub(crate) fn present<F: QueryFilter>(
        &mut self,
        commands: &mut Commands,
        owner: Entity,
        target: Option<(Article, Transform)>,
        roots: &mut Query<&mut Transform, F>,
        populate: impl FnOnce(&mut EntityCommands, Article),
    ) {
        if let Some((article, entity)) = self.shown {
            if let Some((next, pose)) = target
                && article == next
                && let Ok(mut tf) = roots.get_mut(entity)
            {
                tf.set_if_neq(pose);
                return;
            }
            self.clear(commands);
        }
        if let Some((article, pose)) = target {
            let mut root = commands.spawn((
                ChildOf(owner),
                PreservedActorPropChild,
                pose,
                Visibility::Inherited,
            ));
            populate(&mut root, article);
            self.shown = Some((article, root.id()));
        }
    }
}
