//! The second furniture wave: pet care, bedroom and cafe pieces.
use super::*;

mod bedroom;
mod cafe;
mod more;
mod pet;

pub(super) fn draw(m: &mut Model, kind: Kind, state: PropState, mood: Mood) {
    use Kind::*;
    match kind {
        PigBed | AutoFeeder | WaterFountain | SnackTower | MudSpa | PigSlide | ScratchPost
        | TrophyCase => pet::draw(m, kind, state),
        CanopyBed | Nightstand | Wardrobe | Dresser | ChestDrawers | FoldingScreen | CoatRack
        | BedBench => bedroom::draw(m, kind, state),
        DiningTable | BarCounter | BarStool | DessertCase | EspressoMachine | BakeryOven
        | TeaCart | MenuBoard => cafe::draw(m, kind, state, mood),
        _ => more::draw(m, kind, state, mood),
    }
}
