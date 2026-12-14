//! Additional home props. Each piece keeps its own silhouette and moving parts.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

mod appliances;
mod bath;
mod ceiling;
mod decor;
mod leisure;
mod music;
mod toys;
mod wall;

const WOOD: u32 = 0xb77b4e;
const BRICK: u32 = 0xc56d61;
const GREEN: u32 = 0x4d946c;
const DARK: u32 = 0x354454;
const WHITE: u32 = 0xf8efd9;

pub(super) fn draw(m: &mut Model, kind: Kind, state: PropState, mood: Mood) {
    use Kind::*;
    match kind {
        Shower => bath::shower(m, state),
        Bathtub => bath::bathtub(m),
        Toilet => bath::toilet(m),
        Vanity => bath::vanity(m),
        TowelRail => bath::towel_rail(m),
        Hamper => bath::hamper(m),
        Painting => wall::painting(m),
        PigPortrait => wall::pig_portrait(m),
        WallClock => wall::wall_clock(m, state),
        Curtains => wall::curtains(m, state),
        HangingPlanter => wall::hanging_planter(m, state),
        WindChime => wall::wind_chime(m, state),
        CeilingLamp => ceiling::ceiling_lamp(m, state, mood),
        Chandelier => ceiling::chandelier(m, state, mood),
        PendantLamp => ceiling::pendant_lamp(m, state, mood),
        CeilingFan => ceiling::ceiling_fan(m, state),
        PaperLantern => ceiling::paper_lantern(m, state, mood),
        StarProjector => ceiling::star_projector(m, state),
        Vase => decor::vase(m),
        PhotoFrame => decor::photo_frame(m),
        Sculpture => decor::sculpture(m),
        BookStack => decor::book_stack(m),
        WallShelf => decor::wall_shelf(m),
        Terrarium => decor::terrarium(m),
        Guitar => music::guitar(m, state),
        DrumKit => music::drum_kit(m, state),
        Speaker => music::speaker(m, state),
        Radio => music::radio(m, state),
        Projector => music::projector(m, state),
        Microphone => music::microphone(m, state),
        TrainSet => toys::train_set(m, state),
        BuildingBlocks => toys::building_blocks(m, state),
        ToyBox => toys::toy_box(m, state),
        PlushPig => toys::plush_pig(m, state),
        Kite => toys::kite(m, state),
        Pinwheel => toys::pinwheel(m, state),
        Washer => appliances::washer(m, state),
        AirConditioner => appliances::air_conditioner(m, state),
        Heater => appliances::heater(m, state),
        Humidifier => appliances::humidifier(m, state),
        VacuumRobot => appliances::vacuum_robot(m, state),
        Toaster => appliances::toaster(m, state),
        Hammock => leisure::hammock(m, state),
        Telescope => leisure::telescope(m),
        ExerciseBike => leisure::exercise_bike(m, state),
        PicnicBasket => leisure::picnic_basket(m),
        Beanbag => leisure::beanbag(m),
        Swing => leisure::swing(m, state),
        _ => {}
    }
}
