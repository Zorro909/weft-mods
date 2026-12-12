//! Engines: they make energy and push it into the block their trunk points at (a timber tube,
//! a quarry, any mod's machine), and offer it to `conductor` networks too. The spring engine is
//! wound by hand (`wind`) and runs down while a redstone signal doesn't brake it; it never
//! overheats. The ember engine burns fuel, makes four times as much, and stops to cool down when
//! its energy has nowhere to go. It never burns lava.

mod model;
mod piston;
mod run;
mod wind;

pub use model::turn;
use strum::FromRepr;
use weft_sdk::{
    Arg, Block, Component, ENERGY, Energy, Holder, Item, ItemStack, Menu, Registry, S, Slots, Ui,
    World, abi, component_flags, ratio, tool_tier, value,
};
#[cfg(feature = "showcase")]
pub use wind::FULL as FULL_SPRING;

pub static SPRING_ENGINE: Block = Block::named("spring_engine");
pub static EMBER_ENGINE: Block = Block::named("ember_engine");
static EMBER_MENU: Menu = Menu::named("ember_engine");
static LAVA_BUCKET: Item = Item::named("base:lava_bucket");
/// What an ember engine's fuel slot takes: any fuel but lava.
const EMBER_FUEL: &str = "#fuel !base:lava_bucket";

value! {
    /// An engine's state: its kind (`Kind`), `heat` 0..1000, `overheated` (1 while it cools
    /// down), the ticks of fuel left burning out of `burn_max`, `stroke` (anything but 0 while
    /// the piston makes a stroke), and the energy `wound` into the spring.
    #[derive(Default)]
    pub struct Engine {
        pub kind: u32,
        pub heat: u32,
        pub overheated: u32,
        pub burn: u32,
        pub burn_max: u32,
        pub stroke: u32,
        /// Former piston entity ID, kept for the saved layout.
        pub piston: u64,
        // Last, so engines saved before it load with their spring run down.
        pub wound: u32,
    }
}
pub static ENGINE: Component<Engine> = Component::named("cogwork:engine");

/// Which engine it is. Kept in `Engine::kind` as its number, so the order is part of the save
/// format.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, FromRepr)]
#[repr(u32)]
pub enum Kind {
    /// Runs down a spring wound by hand.
    #[default]
    Spring,
    /// Burns fuel.
    Ember,
}

impl Engine {
    /// An engine of `kind`, cold and at rest.
    fn of(kind: Kind) -> Engine {
        Engine {
            kind: kind as u32,
            ..Engine::default()
        }
    }

    pub fn kind(&self) -> Kind {
        Kind::from_repr(self.kind).unwrap_or_default()
    }

    /// Whether it has stopped to cool down.
    pub fn is_overheated(&self) -> bool {
        self.overheated != 0
    }

    /// Whether its piston is making a stroke.
    pub fn is_stroking(&self) -> bool {
        self.stroke != 0
    }
}

pub use run::push_into;

pub fn register(r: &mut Registry) {
    r.entity_component(
        &ENGINE,
        Engine::default(),
        component_flags::SAVE | component_flags::SYNC_MENU,
    );
    r.system(&ENGINE, run::tick_engines);
    spring_engine(r);
    ember_engine(r);
}

/// Wound with an empty hand, with no slots or screen.
fn spring_engine(r: &mut Registry) {
    model::engine(r.block(&SPRING_ENGINE), "spring")
        .animated_part(piston::SPRING_MODEL, piston::CLIP)
        .hardness(1.5)
        .mined_by("axe", tool_tier::HAND)
        .tab(&crate::TAB)
        .attach_with(&ENGINE, Engine::of(Kind::Spring))
        .attach_with(&ENERGY, gives(1_000, 50));
}

/// Keeps its screen even for the wrench, which turns it while sneaking: tubes find its `fuel`
/// slot through the menu it opens.
fn ember_engine(r: &mut Registry) {
    model::engine(r.block(&EMBER_ENGINE), "ember")
        .animated_part(piston::EMBER_MODEL, piston::CLIP)
        .hardness(3.0)
        .mined_by("axe", tool_tier::HAND)
        .tab(&crate::TAB)
        .attach_with(&ENGINE, Engine::of(Kind::Ember))
        .attach_with(&ENERGY, gives(10_000, 200))
        .inventory(1)
        .opens(&EMBER_MENU);
    r.menu(&EMBER_MENU)
        .group("fuel", Slots::single().accepts(EMBER_FUEL).holder())
        .player_inventory()
        .screen(ember_screen);
}

/// Whether an ember engine burns `stack`: lava it leaves where it is, even a bucket put in its
/// slot before it refused them.
fn burns(stack: ItemStack) -> bool {
    stack.item != LAVA_BUCKET.id()
}

/// Refuses `stack` from a tube when the engine `at` is an ember engine that doesn't burn it.
/// None for anything else, which takes items by the slot names alone.
pub fn insert(world: &World, at: Holder, stack: ItemStack, _simulate: bool) -> Option<ItemStack> {
    let engine = world.component(at, &ENGINE)?;
    (engine.kind() == Kind::Ember && !burns(stack)).then_some(stack)
}

/// An engine's store of `capacity` energy, empty, giving out up to `max_out` a tick to
/// `conductor` networks.
fn gives(capacity: i64, max_out: i64) -> Energy {
    Energy {
        capacity,
        max_out,
        ..Energy::default()
    }
}

/// The ember engine's screen, above the player's inventory:
///
/// ```text
/// +-------------------------------------+
/// | Ember Engine                        |
/// |  /\    [#####.....]                 |  fuel left burning, stored energy
/// | [ ]    5000 / 10000 energy          |  fuel
/// |        Heat 40%                     |  or "Overheated: cooling down"
/// +-------------------------------------+
/// ```
fn ember_screen(ui: &mut Ui) {
    ui.panel("panel", S::column().pad(7.0).gap(4.0), |ui| {
        ui.title();
        ui.row(S::row().gap(10.0), |ui| {
            ui.column(S::column().gap(2.0).center(), |ui| {
                ui.progress_bind_dir(
                    "flame",
                    S::default().size(14.0, 14.0),
                    abi::ui_dir::UP,
                    |view| {
                        view.menu_component(&ENGINE)
                            .map_or(0.0, |engine| ratio(engine.burn, engine.burn_max))
                    },
                );
                ui.group("fuel");
            });
            ui.column(S::column().gap(3.0), |ui| {
                crate::machine::power_bar(ui);
                ui.text_bind(|view, out| {
                    let engine = view.menu_component(&ENGINE).unwrap_or_default();
                    let key = if engine.is_overheated() {
                        "cogwork.engine.overheated"
                    } else {
                        "cogwork.engine.heat"
                    };
                    out.set(key, &[Arg::Int(engine.heat as i64 / 10)]);
                });
            });
        });
        ui.player_inventory(true);
    });
}

#[cfg(test)]
mod tests {
    use std::mem::{offset_of, size_of};

    use super::{Engine, Kind};

    #[test]
    fn engine_state_keeps_the_layout_used_in_older_saves() {
        assert_eq!(offset_of!(Engine, kind), 0);
        assert_eq!(offset_of!(Engine, heat), 4);
        assert_eq!(offset_of!(Engine, overheated), 8);
        assert_eq!(offset_of!(Engine, burn), 12);
        assert_eq!(offset_of!(Engine, burn_max), 16);
        assert_eq!(offset_of!(Engine, stroke), 20);
        assert_eq!(
            offset_of!(Engine, piston),
            24,
            "slot for the old piston entity ID"
        );
        assert_eq!(offset_of!(Engine, wound), 32);
        assert_eq!(size_of::<Engine>(), 40);
    }

    #[test]
    fn an_unknown_saved_kind_reads_as_the_default() {
        let engine = Engine {
            kind: 99,
            ..Engine::default()
        };
        assert_eq!(engine.kind(), Kind::Spring, "a kind from a newer cogwork");
    }
}
