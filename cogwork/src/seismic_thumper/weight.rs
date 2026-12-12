//! The thumper's weight: an owned entity in its frame, shaped by
//! `assets/models/seismic_thumper_weight.geo.json`, a riveted steel weight on a rod that runs up
//! through the yoke, resting raised. Each drop plays the clip `thump` of
//! `assets/animations/seismic_thumper_weight.animation.json`: it falls onto the strike plate, then
//! is wound up again. The ground booms and dust flies off the plate.

use weft_sdk::{
    Component, Dir, EntityKind, Holder, Output, Particle, Registry, Vec3, World, value,
};

use super::SURVEY;
use crate::lib::Pos;

/// One two-second clip, with plate contact at 120 ms including the boom's attack.
pub(super) const THUMP_EVERY: u64 = 40;
const FALL_TICKS: u64 = 2;

pub static STROKE: Component<Stroke> = Component::named("cogwork:thumper_stroke");

value! {
    #[derive(Default)]
    pub struct Stroke {
        pub next: u64,
        pub impact: u64,
    }
}

impl Stroke {
    fn start(&mut self, now: u64) -> bool {
        if now < self.next {
            return false;
        }
        self.next = now.saturating_add(THUMP_EVERY);
        self.impact = now.saturating_add(FALL_TICKS);
        true
    }

    fn lands(&mut self, now: u64) -> bool {
        if self.impact == 0 || now < self.impact {
            return false;
        }
        let on_time = now == self.impact;
        self.impact = 0;
        on_time
    }
}

static WEIGHT: EntityKind = EntityKind::named("seismic_thumper_weight");
/// What flies off the strike plate as the weight lands.
static DUST: Particle = Particle::named("core:poof");

/// The model, its texture and the file of its clip, and the clip.
const MODEL: &str = "seismic_thumper_weight";
const THUMP: &str = "thump";
/// How far above the floor of its block the strike plate lies.
const PLATE: f64 = 3.0 / 16.0;

pub fn register(r: &mut Registry) {
    r.entity_component(&STROKE, Stroke::default(), 0);
    // Small enough to stay inside the frame, so aiming at it aims at the block.
    crate::owned::kind(r.entity(&WEIGHT), claims)
        .texture(MODEL)
        .animations(MODEL)
        .size(0.25, 0.25);
    r.set_model(&WEIGHT, MODEL);
}

fn claims(world: &World, owner: u64, id: u64) -> bool {
    world
        .component(Holder::block_id(owner), &SURVEY)
        .is_some_and(|survey| survey.weight == id)
}

/// Keeps the weight `id` of the thumper `owner` at `pos`, gearbox to the right of `front`, in its
/// frame; returns its id.
pub fn place(world: &World, owner: u64, pos: Pos, front: Dir, id: u64) -> u64 {
    let yaw = crate::owned::yaw(front);
    crate::owned::place(world, owner, id, &WEIGHT, pos.floor_middle(), yaw)
}

/// Keep the impact of a drop already in flight if the survey loses power.
pub fn show(world: &World, owner: u64, id: u64, pos: Pos, thumping: bool) {
    let Some(stroke) = world.component_mut(owner, &STROKE) else {
        return;
    };
    let now = world.game_time();
    if thumping && stroke.start(now) {
        world.action_play(id, THUMP, false);
    }
    if !stroke.lands(now) {
        return;
    }
    world.play_sound(&crate::sounds::THUMP, pos.center(), 1.0);
    let plate = pos.floor_middle() + Vec3::new(0.0, PLATE, 0.0);
    let burst = world.spawn_particles(&DUST, plate).count(10);
    drop(
        burst
            .spread(0.4)
            .velocity(Vec3::new(0.0, 0.05, 0.0))
            .speed(0.12),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_impact_when_the_weight_lands_even_if_power_cuts_out() {
        let mut stroke = Stroke::default();
        assert!(stroke.start(17));
        assert!(!stroke.lands(17));
        assert!(!stroke.lands(18));
        assert!(stroke.lands(19));
        assert!(!stroke.lands(19));
        assert!(!stroke.start(56));
        assert!(stroke.start(57));
        assert!(!stroke.lands(120), "no stale boom when reloaded");
    }

    #[test]
    fn the_weight_has_its_model_clip_and_texture() {
        for file in [
            format!("models/{MODEL}.geo.json"),
            format!("animations/{MODEL}.animation.json"),
            format!("textures/entity/{MODEL}.png"),
        ] {
            assert!(crate::has_asset(&file), "no {file}");
        }
        let clips = include_str!("../../assets/animations/seismic_thumper_weight.animation.json");
        assert!(
            clips.contains("\"animation.seismic_thumper_weight.thump\""),
            "the clip"
        );
        assert!(
            clips.contains("\"animation_length\": 2"),
            "as long as a thump's turn"
        );
    }
}
