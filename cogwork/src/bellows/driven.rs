//! The driven bellows: the hand bellows' driven counterpart, a separate machine. Fed 20 energy a
//! tick by an engine, a shaft or an axle, a cog on its beam turns and pumps its bag (an owned
//! entity looping the clip `pump`); after a second of feeding without a break it blows into the
//! block its nozzle points at, and a furnace there cooks twice as fast. A feed short of its draw
//! never gets that far, so half the energy can't buy most of the speed. Blowing into a blast
//! furnace, it works four times as hard: 80 a tick, and each tick it blows there is a tick of
//! draft it keeps until the furnace uses it (`bellows::take_draft`), a few at most.
//!
//! It runs whether or not something is there to blow into.
//!
//! Time its area missed (unloaded, or the world's time jumped) is paid for at its draw like any
//! other; short of that it stops and winds up again. A furnace catching up on time the bellows
//! hasn't paid for gets no draft for it.

mod draft;

use draft::{Draft, Status, last_draw, ticks_paid};
use weft_sdk::{
    Arg, Component, ENERGY, EntityKind, Holder, Menu, Output, Registry, S, SystemBatch, Ui, World,
    component_flags,
};

use super::DRIVEN_BELLOWS;
use crate::lib::{Pos, TypedWorld};
use crate::machine;

static BAG: EntityKind = EntityKind::named("driven_bellows_bag");
static DRIVEN_MENU: Menu = Menu::named("driven_bellows");

/// The energy it takes a tick while it runs, and while it blows into a blast furnace.
const DRAW: i64 = 20;
pub const BLAST_DRAW: i64 = 80;
/// The most energy it takes from engines a tick, and the most it stores.
const MAX_IN: i64 = 100;
const STORES: i64 = 400;
/// The bag's model, its texture and the file of its clip, and the clip.
const MODEL: &str = "driven_bellows_bag";
const PUMP: &str = "pump";
/// Ticks one stroke of the clip takes, and how far into it the bag is squeezed flat: the
/// whoosh and the puffs.
const STROKE_TICKS: u64 = 20;
const SQUEEZED_AT: u64 = 10;
/// Puffs out of the furnace a stroke.
const STROKE_PUFFS: u32 = 2;

static DRAFT: Component<Draft> = Component::named("cogwork:draft");

pub fn register(r: &mut Registry) {
    r.entity_component(
        &DRAFT,
        Draft::default(),
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&DRAFT, tick);
    super::block(r.block(&DRIVEN_BELLOWS), "driven_bellows")
        .attach(&DRAFT)
        .attach(&crate::owned::LOOPING)
        .attach_with(&ENERGY, machine::energy(STORES, MAX_IN))
        .attach(&machine::METER)
        .opens(&DRIVEN_MENU);
    r.menu(&DRIVEN_MENU).screen(screen);
    // Small enough to stay inside the block, so aiming at it aims at the block.
    crate::owned::kind(r.entity(&BAG), claims)
        .texture(MODEL)
        .animations(MODEL)
        .size(0.25, 0.25);
    r.set_model(&BAG, MODEL);
}

fn claims(world: &World, owner: u64, id: u64) -> bool {
    world
        .component(Holder::block_id(owner), &DRAFT)
        .is_some_and(|draft| draft.bag == id)
}

/// Whether the driven bellows `id` blows now.
pub fn blowing(world: &World, id: u64) -> bool {
    world
        .component(Holder::block_id(id), &DRAFT)
        .is_some_and(|draft| draft.blows_at(world.game_time()))
}

/// Takes up to `wanted` ticks of the draft the driven bellows `id` keeps for a blast furnace;
/// the ticks taken, each used once.
pub fn take(world: &World, id: u64, wanted: u32) -> u32 {
    world
        .component_mut(id, &DRAFT)
        .map_or(0, |draft| draft.take(wanted))
}

/// Every driven bellows: fed this tick or not, and its bag pumping while it is.
fn tick(batch: &mut SystemBatch<Draft>) {
    let world = batch.world();
    for (owner, draft, ticks) in batch.iter_mut() {
        let id = owner.entity;
        let Some(pos) = world.block_location(id).map(Pos::from) else {
            continue;
        };
        if !world.block_typed(pos).is(&DRIVEN_BELLOWS) {
            continue;
        }
        machine::start_meter(&world, id);
        let into_blast =
            crate::blast_furnace::is_part(world.block_typed(super::target(&world, pos)));
        let paid = feed(&world, id, draw(into_blast), ticks);
        let blown = draft.count_ticks(ticks, paid, world.game_time());
        if into_blast {
            draft.keep(blown);
        }
        show(&world, id, pos, draft);
    }
}

/// Takes `ticks` ticks of `draw` from the store of the driven bellows `id`, a whole tick's or
/// none of it each; the ticks it was paid for.
fn feed(world: &World, id: u64, draw: i64, ticks: u32) -> u32 {
    let paid = world.component_mut(id, &ENERGY).map_or(0, |energy| {
        let paid = ticks_paid(energy.stored, ticks, draw);
        energy.stored -= draw * i64::from(paid);
        paid
    });
    let (drawn, wanted) = last_draw(draw, paid, ticks);
    machine::note_drawn(world, id, drawn, wanted);
    paid
}

/// The energy a tick it takes, blowing into a blast furnace or not.
fn draw(into_blast: bool) -> i64 {
    if into_blast { BLAST_DRAW } else { DRAW }
}

/// Keeps the bag of the driven bellows `id` at `pos` in place and pumping while it is fed, with
/// a whoosh each stroke and a puff out of the furnace it blows into.
fn show(world: &World, id: u64, pos: Pos, draft: &mut Draft) {
    let front = machine::front(world, pos);
    let yaw = crate::owned::yaw(front);
    draft.bag = crate::owned::place(world, id, draft.bag, &BAG, pos.floor_middle(), yaw);
    let pumping = draft.status() != Status::NoPower;
    let now = world.game_time();
    if crate::owned::keep_looping(world, id, draft.bag, PUMP, pumping) {
        draft.stroke_from = now;
    }
    let into_stroke = now.saturating_sub(draft.stroke_from) % STROKE_TICKS;
    if !pumping || into_stroke != SQUEEZED_AT {
        return;
    }
    world.play_sound(&crate::sounds::DRIVEN_BELLOWS, pos.center(), 1.0);
    if draft.status() == Status::Blowing {
        super::puff(world, pos.toward(front), STROKE_PUFFS);
    }
}

/// The driven bellows' screen:
///
/// ```text
/// +--------------------------------------------+
/// | Driven Bellows                             |
/// | [#####.....]                               |  stored energy
/// | 200 / 400 energy                           |
/// | Using 20 energy a tick                     |  drawn last tick
/// | Blowing: the furnace cooks twice as fast   |  status
/// +--------------------------------------------+
/// ```
fn screen(ui: &mut Ui) {
    ui.panel("panel", S::column().pad(7.0).gap(4.0), |ui| {
        ui.title();
        machine::power_bar(ui);
        machine::meter_line(ui);
        ui.text_bind(|view, out| {
            let draft = view.menu_component(&DRAFT).unwrap_or_default();
            let status: &str = draft.status().into();
            // What it wanted last tick is its draw, at the furnace it blows into.
            let meter = view.menu_component(&machine::METER).unwrap_or_default();
            let draw = if meter.wanted > 0 { meter.wanted } else { DRAW };
            out.set(
                &format!("cogwork.driven_bellows.{status}"),
                &[Arg::Int(draw)],
            );
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bag_has_its_model_clip_and_texture() {
        for file in [
            format!("models/{MODEL}.geo.json"),
            format!("animations/{MODEL}.animation.json"),
            format!("textures/entity/{MODEL}.png"),
        ] {
            assert!(crate::has_asset(&file), "no {file}");
        }
        let clips = include_str!("../../assets/animations/driven_bellows_bag.animation.json");
        assert!(
            clips.contains("\"animation.driven_bellows_bag.pump\""),
            "the clip"
        );
        let length = format!("\"animation_length\": {}", STROKE_TICKS as f32 / 20.0);
        assert!(clips.contains(&length), "a stroke long");
        assert!(clips.contains("\"loop\": true"), "it loops");
    }
}
