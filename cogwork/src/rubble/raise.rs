//! A washer, flotation cell or leaching vat works the first ore in its input.
//! Other grades pass straight through, even without fluid or power.

use weft_sdk::{Holder, Inventory, ItemStack, SlotGroup, StackData, World};

use super::{Grade, ore_of, ore_rubble};
use crate::store::insert_into;

pub enum Next {
    Idle,
    Full,
    Ready(Transfer),
}

pub struct Transfer {
    input: SlotGroup<'static>,
    slot: u32,
    inventory: Inventory,
    product: ItemStack,
}

pub fn prepare(world: &World, id: u64, raise: fn(Grade) -> Option<Grade>) -> Next {
    let inventory = world.inventory(Holder::block_id(id));
    let input = inventory.group("input");
    for slot in 0..input.len() {
        let stack = input.get(slot);
        let Some((ore, grade)) = ore_of(&stack) else {
            continue;
        };
        if let Some(next) = raise(grade) {
            return Next::Ready(Transfer {
                input,
                slot,
                inventory,
                product: ore_rubble(ore, next, 1),
            });
        }
        let left = insert_into(inventory.group("output"), stack, false);
        if left == stack {
            return Next::Full;
        }
        input.set(slot, left);
        return Next::Idle;
    }
    Next::Idle
}

impl Transfer {
    pub fn room(&self) -> bool {
        insert_into(self.inventory.group("output"), self.product, true).is_empty()
    }

    /// The machine checked room and paid for one piece in this same tick.
    pub fn finish(self) {
        insert_into(self.inventory.group("output"), self.product, false);
        self.input
            .set(self.slot, self.input.get(self.slot).shrink(1));
    }
}
