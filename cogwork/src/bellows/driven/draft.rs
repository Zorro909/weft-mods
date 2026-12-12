//! Power, wind-up and draft held for a blast furnace.

use strum::{IntoStaticStr, VariantArray};
use weft_sdk::value;

/// Ticks in a row it must be fed before it blows: a second to get the fire going.
const WIND_UP: u32 = 20;
/// The most ticks of draft it keeps for a blast furnace: enough for the two to tick in either
/// order, too few to save energy up for later.
const DRAFT_KEPT: u32 = 4;

value! {
    /// A driven bellows' state: its `bag` (an entity), the game time the bag's clip started
    /// (`stroke_from`), the ticks in a row it has been `fed`, counted up to `WIND_UP`, the game
    /// time it was last fed (`fed_at`), and the ticks of draft it blew into a blast furnace that
    /// the furnace hasn't used yet (`kept`).
    #[derive(Default)]
    pub struct Draft {
        pub bag: u64,
        pub stroke_from: u64,
        pub fed: u32,
        pub fed_at: u64,
        pub kept: u32,
    }
}

/// What the driven bellows is doing, from the ticks it has been fed; its screen says
/// `cogwork.driven_bellows.<name>`. Never saved.
#[derive(Clone, Copy, PartialEq, Eq, Debug, IntoStaticStr, VariantArray)]
#[strum(serialize_all = "snake_case")]
pub(super) enum Status {
    NoPower,
    /// Fed, and getting the fire going.
    Starting,
    Blowing,
}

impl Draft {
    /// Counts `ticks` ticks at game time `now`, the first `paid` of them fed: on when it was
    /// fed for all of them, started over otherwise. The ticks of them it blew, wound up and fed.
    pub(super) fn count_ticks(&mut self, ticks: u32, paid: u32, now: u64) -> u32 {
        // The tick that winds it up blows already.
        let wound_up_after = WIND_UP.saturating_sub(self.fed + 1);
        let blown = paid.saturating_sub(wound_up_after);
        if paid < ticks {
            self.fed = 0;
            return blown;
        }
        self.fed = self.fed.saturating_add(ticks).min(WIND_UP);
        self.fed_at = now;
        blown
    }

    /// Keeps `blown` ticks of draft for a blast furnace, up to `DRAFT_KEPT`.
    pub(super) fn keep(&mut self, blown: u32) {
        self.kept = self.kept.saturating_add(blown).min(DRAFT_KEPT);
    }

    /// Hands over up to `wanted` ticks of the draft it keeps; the ticks handed over.
    pub(super) fn take(&mut self, wanted: u32) -> u32 {
        let taken = wanted.min(self.kept);
        self.kept -= taken;
        taken
    }

    /// Whether it blows at game time `now`: wound up, and fed this tick or the one before, as
    /// the furnace may tick before or after it.
    pub(super) fn blows_at(&self, now: u64) -> bool {
        self.status() == Status::Blowing && now.saturating_sub(self.fed_at) <= 1
    }

    pub(super) fn status(&self) -> Status {
        match self.fed {
            0 => Status::NoPower,
            fed if fed < WIND_UP => Status::Starting,
            _ => Status::Blowing,
        }
    }
}

pub(super) fn last_draw(draw: i64, paid: u32, ticks: u32) -> (i64, i64) {
    match ticks {
        0 => (0, 0),
        _ if paid == ticks => (draw, draw),
        _ => (0, draw),
    }
}

/// The ticks, of `ticks`, that `stored` energy pays for at `draw` a tick.
pub(super) fn ticks_paid(stored: i64, ticks: u32, draw: i64) -> u32 {
    u32::try_from(stored.max(0) / draw).map_or(ticks, |affordable| affordable.min(ticks))
}

#[cfg(test)]
mod tests {
    use super::super::{BLAST_DRAW, DRAW, MAX_IN, STORES};
    use super::*;
    use crate::blast_furnace::{Blast, SMELT_TICKS};

    /// The status after `ticks` ticks, fed on those `fed` says.
    fn after(ticks: u32, fed: impl Fn(u32) -> bool) -> Status {
        let mut draft = Draft::default();
        for tick in 0..ticks {
            draft.count_ticks(1, u32::from(fed(tick)), u64::from(tick));
        }
        draft.status()
    }

    /// A draft blowing at game time `now`, fed every tick so far.
    fn blowing_at(now: u64) -> Draft {
        let mut draft = Draft::default();
        draft.count_ticks(WIND_UP, WIND_UP, now);
        draft
    }

    /// A tick of a bellows blowing into a blast furnace, `paid` of its `ticks` fed.
    fn blow(draft: &mut Draft, ticks: u32, paid: u32, now: u64) {
        let blown = draft.count_ticks(ticks, paid, now);
        draft.keep(blown);
    }

    /// A blast furnace's call for `ticks`, with iron and coke for five blooms, taking its draft
    /// from `draft`.
    fn smelt(blast: &mut Blast, draft: &mut Draft, ticks: u32) -> u32 {
        let mut blooms = 0;
        blast.smelt(
            ticks,
            5,
            |wanted| draft.take(wanted),
            || {
                blooms += 1;
                true
            },
        );
        blooms
    }

    #[test]
    fn a_steady_feed_blows_after_a_second() {
        assert_eq!(after(0, |_| true), Status::NoPower, "not fed yet");
        assert_eq!(after(1, |_| true), Status::Starting, "fed once");
        assert_eq!(after(WIND_UP - 1, |_| true), Status::Starting, "nearly");
        assert_eq!(after(WIND_UP, |_| true), Status::Blowing, "a second on");
        assert_eq!(after(500, |_| true), Status::Blowing, "and on");
    }

    #[test]
    fn half_the_energy_never_blows() {
        let every_other = |tick: u32| tick.is_multiple_of(2);
        for ticks in [WIND_UP, 2 * WIND_UP, 501] {
            assert_ne!(after(ticks, every_other), Status::Blowing, "{ticks} ticks");
        }
    }

    #[test]
    fn a_tick_without_energy_starts_it_over() {
        let mut draft = blowing_at(100);
        draft.count_ticks(1, 0, 101);
        assert_eq!(draft.status(), Status::NoPower, "stopped");
        draft.count_ticks(1, 1, 102);
        assert_eq!(draft.status(), Status::Starting, "from the start");
    }

    #[test]
    fn missed_time_it_cannot_pay_for_stops_it() {
        // 6,000 ticks missed with a full store of 400: twenty ticks' worth.
        let paid = ticks_paid(STORES, 6_000, DRAW);
        assert_eq!(paid, 20, "a tick of 20 each");
        let mut draft = blowing_at(100);
        draft.count_ticks(6_000, paid, 6_100);
        assert!(!draft.blows_at(6_100), "no draft for the missed time");
        assert_eq!(draft.status(), Status::NoPower, "it winds up again");
    }

    #[test]
    fn missed_time_paid_for_keeps_it_blowing() {
        let mut draft = blowing_at(100);
        draft.count_ticks(15, ticks_paid(STORES, 15, DRAW), 115);
        assert!(draft.blows_at(115), "paid for all 15");
    }

    #[test]
    fn a_furnace_catching_up_first_gets_no_draft() {
        let draft = blowing_at(100);
        assert!(draft.blows_at(100), "the tick it was fed");
        assert!(draft.blows_at(101), "the next, ticking before it");
        assert!(
            !draft.blows_at(6_100),
            "after a jump it hasn't paid for yet"
        );
    }

    #[test]
    fn it_blows_from_the_tick_it_is_wound_up() {
        let mut draft = Draft::default();
        assert_eq!(
            draft.count_ticks(WIND_UP - 1, WIND_UP - 1, 19),
            0,
            "winding up"
        );
        assert_eq!(draft.count_ticks(1, 1, 20), 1, "wound up");
        assert_eq!(draft.count_ticks(60, 60, 80), 60, "every tick paid");
        assert_eq!(draft.count_ticks(60, 5, 140), 5, "only those paid");
    }

    #[test]
    fn a_furnace_catching_up_gets_only_the_draft_kept_for_it() {
        let mut draft = blowing_at(100);
        let mut blast = Blast::default();
        for now in 101..1_301 {
            blow(&mut draft, 1, 1, now);
        }
        // Its area was away 1,200 ticks; the engine hands them over in calls of 60.
        let blooms: u32 = (0..20).map(|_| smelt(&mut blast, &mut draft, 60)).sum();
        assert_eq!(blooms, 0, "no bloom for draft it didn't get");
        assert_eq!(blast.heat, DRAFT_KEPT, "the few ticks kept");
    }

    #[test]
    fn repeated_calls_at_one_game_time_use_each_tick_of_draft_once() {
        let mut draft = blowing_at(100);
        blow(&mut draft, 1, 1, 101);
        let mut blast = Blast::default();
        for _ in 0..20 {
            smelt(&mut blast, &mut draft, 60);
        }
        assert_eq!(blast.heat, 1, "the one tick it blew, not 1,200");
    }

    #[test]
    fn a_bellows_catching_up_keeps_only_a_few_ticks() {
        let mut draft = blowing_at(100);
        let mut blast = Blast::default();
        let paid = ticks_paid(STORES, 1_200, BLAST_DRAW);
        blow(&mut draft, 1_200, paid, 1_300);
        let blooms: u32 = (0..1_200).map(|_| smelt(&mut blast, &mut draft, 1)).sum();
        assert_eq!(
            blooms, 0,
            "the furnace ticked on while the bellows was away"
        );
        assert_eq!(
            blast.heat, DRAFT_KEPT,
            "paid ticks, but no more than it keeps"
        );
    }

    #[test]
    fn one_bellows_works_one_furnace() {
        let mut draft = blowing_at(0);
        let (mut first, mut second) = (Blast::default(), Blast::default());
        let mut blooms = 0;
        for now in 1..=2 * u64::from(SMELT_TICKS) {
            blow(&mut draft, 1, 1, now);
            blooms += smelt(&mut first, &mut draft, 1) + smelt(&mut second, &mut draft, 1);
        }
        assert_eq!(blooms, 2, "two blooms in 800 ticks of draft, not four");
        assert_eq!(first.heat + second.heat, 0, "every tick of draft used once");
    }

    #[test]
    fn only_the_last_tick_is_on_the_meter() {
        assert_eq!(last_draw(BLAST_DRAW, 5, 60), (0, 80));
        assert_eq!(last_draw(DRAW, 5, 5), (20, 20));
        assert_eq!(last_draw(DRAW, 0, 0), (0, 0));
    }

    #[test]
    fn an_empty_store_pays_for_nothing() {
        assert_eq!(ticks_paid(0, 1, DRAW), 0);
        assert_eq!(ticks_paid(DRAW - 1, 1, DRAW), 0);
        assert_eq!(ticks_paid(DRAW, 1, DRAW), 1);
    }

    #[test]
    fn into_a_blast_furnace_its_store_pays_for_fewer_ticks() {
        assert_eq!(ticks_paid(STORES, 6_000, BLAST_DRAW), 5, "five ticks of 80");
        const { assert!(BLAST_DRAW <= MAX_IN, "an engine can keep it fed") };
    }

    #[test]
    fn every_status_has_a_name() {
        for &status in Status::VARIANTS {
            let key = format!("cogwork.driven_bellows.{}", <&str>::from(status));
            assert!(crate::translated(&key), "{key} in every lang file");
        }
    }

    #[test]
    fn what_a_driven_bellows_keeps_is_saved_as_laid_out() {
        use std::mem::offset_of;
        assert_eq!(offset_of!(Draft, bag), 0, "its bag");
        assert_eq!(offset_of!(Draft, stroke_from), 8, "when its clip started");
        assert_eq!(offset_of!(Draft, fed), 16, "the ticks it was fed");
        assert_eq!(offset_of!(Draft, fed_at), 24, "when it was last fed");
        assert_eq!(offset_of!(Draft, kept), 32, "the draft it keeps");
    }
}
