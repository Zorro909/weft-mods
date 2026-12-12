//! A grinding mill's tick: hand on the raw ore by its front, then, with water, sand and room
//! for what it gives, put energy into the first Ore Rubble of its input until that is paid for
//! and ground, the runner turning meanwhile. Water and sand are taken only by a finished grind.

use weft_sdk::{Holder, ItemStack, SlotGroup, StackData, SystemBatch, World};

use super::supply::Supplies;
use super::{GRINDING_MILL, Grinder, Status, runner};
use crate::lib::{Pos, TypedWorld};
use crate::liquid::HELD;
use crate::machine::{self, Payment};
use crate::rubble::grinding::{self, WATER_PER_GRIND};
use crate::rubble::{Grade, ore_of};

/// The most energy it puts into grinding a tick, and the energy one Ore Rubble takes: a second's
/// grinding at full power.
const DRAW: i64 = 40;
const GRIND_COST: i64 = 800;

pub fn tick(batch: &mut SystemBatch<Grinder>) {
    let world = batch.world();
    for (owner, grinder, _) in batch.iter_mut() {
        let id = owner.entity;
        let Some(pos) = world.block_location(id).map(Pos::from) else {
            continue;
        };
        if !world.block_typed(pos).is(&GRINDING_MILL) {
            continue;
        }
        machine::start_meter(&world, id);
        let front = machine::front(&world, pos);
        crate::store::eject_toward(&world, pos, &[front]);
        let status = grind(&world, id, grinder);
        grinder.set_status(status);
        runner::show(&world, id, pos, grinder);
    }
}

/// The first Ore Rubble waiting in `input`: its slot, the raw ore item it grinds into (0 when no
/// loaded mod has one) and its grade.
fn waiting(input: &SlotGroup) -> Option<(u32, u32, Grade)> {
    (0..input.len()).find_map(|slot| {
        let (ore, grade) = ore_of(&input.get(slot))?;
        Some((slot, ore.raw_ore().unwrap_or(0), grade))
    })
}

/// Grinds the first Ore Rubble in the input of the grinding mill `id` once it has what that
/// takes and has paid for it.
fn grind(world: &World, id: u64, grinder: &mut Grinder) -> Status {
    let inventory = world.inventory(Holder::block_id(id));
    let input = inventory.group("input");
    let Some((slot, raw_ore, grade)) = waiting(&input) else {
        return Status::Idle;
    };
    let sand = inventory.group("sand");
    let output = || inventory.group("output");
    let most = ItemStack::new(raw_ore, grade.most_raw_ore());
    let supplies = Supplies {
        water: water(world, id),
        sand: !sand.get(0).is_empty(),
        raw_ore: raw_ore != 0,
        room: raw_ore != 0 && crate::store::insert_into(output(), most, true).is_empty(),
    };
    if let Some(lack) = grinder.lacks(supplies) {
        return lack;
    }
    match machine::pay(world, id, &mut grinder.spent, GRIND_COST, DRAW) {
        Payment::Paid => {}
        Payment::Paying => return Status::Grinding,
        Payment::NoPower => return Status::NoPower,
    }
    let count = grinding::raw_ore(grade, crate::chance::roll(world));
    crate::store::insert_into(output(), ItemStack::new(raw_ore, count), false);
    input.set(slot, input.get(slot).shrink(1));
    use_water(world, id);
    if grinder.ground() {
        sand.set(0, sand.get(0).shrink(1));
    }
    Status::Grinding
}

/// Uses up a grind's water in the grinding mill `id`.
fn use_water(world: &World, id: u64) {
    if let Some(held) = world.component_mut(id, &HELD) {
        held.remove(WATER_PER_GRIND);
    }
}

/// Millibuckets of water the grinding mill `id` holds.
fn water(world: &World, id: u64) -> u32 {
    let held = world
        .component(Holder::block_id(id), &HELD)
        .unwrap_or_default();
    if crate::liquid::is_water(held.liquid) {
        held.amount
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ore_rubble_takes_twenty_ticks_at_full_power() {
        assert_eq!(GRIND_COST / DRAW, 20, "a second at 40 a tick");
    }
}
