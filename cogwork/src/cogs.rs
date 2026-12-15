//! Cogs, the parts every machine here is built from, and the tuning wrench that sets machines.

use weft_sdk::{Item, ItemStack, ItemUse, Registry, Tag, WithComponents, World};

use crate::engines::{EMBER_ENGINE, SPRING_ENGINE};
use crate::lib::{Pos, TypedWorld};
use crate::tube::DIRECTING_TUBE;

pub static WOODEN_COG: Item = Item::named("wooden_cog");
pub static STONE_COG: Item = Item::named("stone_cog");
pub static IRON_COG: Item = Item::named("iron_cog");
pub static GOLD_COG: Item = Item::named("gold_cog");
pub static DIAMOND_COG: Item = Item::named("diamond_cog");
pub static TUNING_WRENCH: Item = Item::named("tuning_wrench");

pub fn register(r: &mut Registry) {
    cog(r, &WOODEN_COG, "wood");
    cog(r, &STONE_COG, "stone");
    cog(r, &IRON_COG, "iron");
    cog(r, &GOLD_COG, "gold");
    cog(r, &DIAMOND_COG, "diamond");
    r.item(&TUNING_WRENCH)
        .max_stack(1)
        .handheld()
        .tag("wrenches")
        .tab(&crate::TAB)
        .on_use(turn_aimed);
}

/// A cog, tagged `cogs` and `cogs/<material>` so recipes of any mod can ask for one or the
/// other.
fn cog(r: &mut Registry, cog: &'static Item, material: &str) {
    r.item(cog)
        .tag("cogs")
        .tag(&format!("cogs/{material}"))
        .tab(&crate::TAB);
}

/// The tuning wrench used on a block that leaves the click to it, as every block does for a
/// sneaking player: this is how it turns an ember engine, which opens its screen otherwise.
fn turn_aimed(click: &mut ItemUse) -> bool {
    let Some((pos, _)) = click.target_block() else {
        return false;
    };
    let (world, pos) = (click.world(), Pos::from(pos));
    let block = world.block_typed(pos);
    if block.is(&SPRING_ENGINE) || block.is(&EMBER_ENGINE) {
        crate::engines::turn(&world, pos);
    } else if block.is(&DIRECTING_TUBE) {
        crate::tube::turn_directing(&world, pos);
    } else {
        return false;
    }
    true
}

/// Whether `player` holds a wrench.
pub fn holds_wrench(world: &World, player: u64) -> bool {
    is_wrench(world.inventory(player).get(world.selected_slot(player)))
}

/// Whether `stack` is a wrench, this mod's or any other tagged `wrenches`.
pub fn is_wrench(stack: ItemStack) -> bool {
    static WRENCHES: Tag = Tag::named("wrenches");
    !stack.is_empty() && WRENCHES.on_item(stack.item)
}

/// The placement outline over a block only the wrench sets: shown for anything else held, as
/// the click goes past such a block to placing (`BlockBuilder::preview_placement`).
pub fn previews_placement(_state: u32, held: ItemStack, _face: u8, sneaking: bool) -> bool {
    sneaking || !is_wrench(held)
}
