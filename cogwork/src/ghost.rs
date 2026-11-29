//! Ghost cells: places on a machine's screen that show an item without holding it. Clicking one
//! sets it to what the cursor holds, and an empty hand clears it; nothing leaves the player's
//! hands. The assembly bench's pattern and the sorting tube's samples are made of them.
//!
//! Machines keep ghosts by a hash of the item's name: items are numbered anew when mods are
//! added or removed, so a number saved with the world could later name another item, and a
//! hash keeps a name of any length in 8 bytes.

use std::collections::HashMap;
use std::sync::OnceLock;

use twox_hash::XxHash3_64;
use weft_sdk::{
    Arg, BlockPos, Channel, ClientView, EntityFilter, Output, Packet, Registry, S, Shape, Ui, Vec3,
    World, abi, entry_count, error, item_name, value,
};

use crate::lib::point;

/// Side of a cell in GUI pixels, the same as a slot.
pub const SLOT: f32 = 18.0;
/// How far from a machine a player may set its ghosts, in blocks: as far as the engine keeps a
/// machine's menu open (`menu::out_of_reach`). A copy of the engine's distance, as the server
/// side of the SDK can't say which menu a player has open.
const REACH: f64 = 8.5;

/// An item as a machine keeps it: the hash of its full name (`base:stick`), `NO_ITEM` for none.
pub type ItemKey = u64;
pub const NO_ITEM: ItemKey = 0;

/// The key to keep for `item` (0 for none).
pub fn key_of(item: u32) -> ItemKey {
    if item == 0 {
        return NO_ITEM;
    }
    hash(item_name(item))
}

/// The key of the item named `name` (`cogwork:oil`), whether or not it is loaded.
pub fn key_of_name(name: &str) -> ItemKey {
    hash(name)
}

/// The item `key` stands for, 0 for none or for one no loaded mod has.
pub fn item_of(key: ItemKey) -> u32 {
    items_by_key().get(&key).copied().unwrap_or(0)
}

/// XXH3, whose values are fixed by its specification, so keys saved with a world stay right.
fn hash(name: &str) -> ItemKey {
    // 0 is no item.
    XxHash3_64::oneshot(name.as_bytes()).max(1)
}

/// Every loaded item by its key, made the first time it is needed: the items don't change while
/// the game runs.
fn items_by_key() -> &'static HashMap<ItemKey, u32> {
    static TABLE: OnceLock<HashMap<ItemKey, u32>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = HashMap::new();
        // Item 0 is no item.
        for item in 1..entry_count(abi::entry_kind::ITEM) {
            let name = item_name(item);
            if let Some(other) = table.insert(hash(name), item) {
                let other = item_name(other);
                error!("cogwork: {other} and {name} share a ghost key; ghosts show {name}");
            }
        }
        table
    })
}

value! {
    /// The ghost of `cell` of the machine `owner` is to be `item` (0 clears it).
    pub struct SetGhost {
        pub owner: u64,
        pub cell: u32,
        pub item: u32,
    }
}
static SET_GHOST: Channel<SetGhost> = Channel::named("set_ghost");

pub fn register(r: &mut Registry) {
    r.packet(&SET_GHOST, set);
}

/// One cell, three parts on top of each other: `under` (a slot, or a picture of one), a button
/// over it that sets the ghost, and the ghost `shown` names (0 for none), drawn smaller. A click
/// reaches the button through the ghost.
pub fn cell(
    ui: &mut Ui,
    under: impl FnOnce(&mut Ui),
    cell: u32,
    shown: impl Fn(&ClientView) -> u32 + Send + Sync + 'static,
) {
    ui.row(S::row().gap(-SLOT), |ui| {
        under(ui);
        let size = S::default().class("cogwork:ghost_cell").size(SLOT, SLOT);
        ui.button("", size, move |view| click(view, cell));
        // Text pixels are half a GUI pixel: 1.5 draws the ghost 12 wide, 3 in from the edges.
        ui.column(S::column().size(SLOT, SLOT).pad(3.0), |ui| {
            ui.text_bind_styled(S::column().scale(1.5), move |view, out| {
                let ghost = match shown(view) {
                    0 => Arg::Text(""),
                    item => Arg::Item(item),
                };
                out.set("cogwork.ghost", &[ghost]);
            });
        });
    });
}

/// Client side of a click on `cell`: sends what is on the cursor.
fn click(view: &ClientView, cell: u32) {
    let Some(owner) = view.menu_owner() else {
        return;
    };
    let client = view.client();
    let item = client.cursor_stack().item;
    client.send(&SET_GHOST, &SetGhost { owner, cell, item });
    client.play_sound(&crate::sounds::GHOST, None, 1.0);
}

/// Server side: sets the ghost when the player is at the machine, whichever kind it is.
fn set(packet: &Packet, asked: SetGhost) {
    let world = packet.world();
    let known = asked.item == 0 || !item_name(asked.item).is_empty();
    if known && player_in_reach(&world, asked.owner, packet.player()) {
        crate::bench::set_ghost(&world, asked.owner, asked.cell, asked.item);
        crate::tube::set_sample(&world, asked.owner, asked.cell, asked.item);
    }
}

/// Whether the player is close enough to change the block's settings.
pub fn player_in_reach(world: &World, block: u64, player: u64) -> bool {
    let Some(player) = world.entity(player) else {
        return false;
    };
    let Some(center) = block_center(world, block) else {
        return false;
    };
    within_reach(center, player.pos)
}

/// Block positions are local to their space. Menu packets arrive in the region's root frame.
fn block_center(world: &World, block: u64) -> Option<Vec3> {
    find_block_center(
        world.block_location(block),
        || world.block_instance_state(block).is_some(),
        || {
            // A large body's origin can be far from the block the player is using.
            let region = Shape::cuboid([f64::from(i32::MIN); 3], [f64::from(i32::MAX) + 1.0; 3]);
            world.entities_in(&region, EntityFilter::any())
        },
        |body| {
            let space = world.in_space(body)?;
            let pos = space.block_location(block)?;
            space.point_in(0, pos.center())
        },
    )
}

/// Looks in body spaces only when the block still exists and has left the root frame.
fn find_block_center(
    root_pos: Option<BlockPos>,
    exists: impl FnOnce() -> bool,
    bodies: impl FnOnce() -> Vec<u64>,
    center_in_body: impl FnMut(u64) -> Option<Vec3>,
) -> Option<Vec3> {
    if let Some(pos) = root_pos {
        return Some(pos.center());
    }
    let bodies = exists().then(bodies)?;
    bodies.into_iter().find_map(center_in_body)
}

/// Whether a block and a player are close enough for a menu action.
fn within_reach(block: Vec3, player: Vec3) -> bool {
    point::distance(block, player) <= REACH
}

#[cfg(test)]
mod tests {
    use super::*;

    /// XXH3 of `base:stick`.
    const STICK_KEY: ItemKey = 0x64bb_9627_730c_0234;

    #[test]
    fn the_keys_never_change() {
        // Ghosts saved with worlds hold these: a change would empty them all.
        assert_eq!(hash("base:stick"), STICK_KEY, "base:stick");
        assert_ne!(
            hash("cogwork:stone_tube"),
            hash("cogwork:stone_cog"),
            "like names differ"
        );
        assert_ne!(
            hash("base:stick"),
            hash("cogwork:stick"),
            "the same name from another mod"
        );
    }

    #[test]
    fn no_item_keeps_the_empty_key() {
        assert_eq!(key_of(0), NO_ITEM, "an empty hand clears the ghost");
        assert_ne!(hash(""), NO_ITEM, "no name hashes to it");
    }

    #[test]
    fn a_root_block_needs_no_body_search() {
        let pos = BlockPos::new(-8, 63, 7);
        let center = find_block_center(
            Some(pos),
            || panic!("the root block is already known"),
            || panic!("a root block has no body"),
            |_| panic!("the root block is already found"),
        );
        assert_eq!(center, Some(Vec3::new(-7.5, 63.5, 7.5)));
    }

    #[test]
    fn a_removed_block_needs_no_body_search() {
        let center = find_block_center(
            None,
            || false,
            || panic!("a removed block has no body"),
            |_| panic!("a removed block has no position"),
        );
        assert_eq!(center, None);
    }

    #[test]
    fn reach_uses_the_center_on_the_body_that_contains_the_block() {
        let center_in_world = Vec3::new(80.25, 63.5, -10.75);
        let center = find_block_center(
            None,
            || true,
            || vec![1, 2, 3],
            |body| match body {
                1 => None,
                2 => Some(center_in_world),
                _ => panic!("the block has already been found"),
            },
        );
        assert_eq!(center, Some(center_in_world));
        let near = center_in_world.offset(2.0, 0.0, 0.0);
        let far = center_in_world.offset(9.0, 0.0, 0.0);
        assert!(within_reach(center.unwrap(), near));
        assert!(!within_reach(center.unwrap(), far));
    }

    #[test]
    fn a_block_with_no_position_in_a_loaded_space_cannot_be_reached() {
        let center = find_block_center(None, || true, || vec![1, 2], |_| None);
        assert_eq!(center, None);
    }

    #[test]
    fn ghosts_are_set_only_from_near_the_machine() {
        let machine = Vec3::new(0.5, 64.0, 0.5);
        let beside = machine.offset(REACH, 0.0, 0.0);
        assert!(within_reach(machine, beside), "at the edge of reach");
        let past = beside.offset(0.1, 0.0, 0.0);
        assert!(!within_reach(machine, past), "just past it");
        assert!(
            !within_reach(machine, machine.offset(0.0, -REACH - 1.0, 0.0)),
            "below it too"
        );
    }
}
