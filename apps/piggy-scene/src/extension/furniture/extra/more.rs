//! Detailed additions to the original furniture groups.
use super::*;

mod decor_music;
mod leisure;
mod living;
mod nature_soft;
mod play_garden;
mod study_kitchen;
mod toys_appliances;
mod wall_bath;

pub(super) fn draw(m: &mut Model, kind: Kind, state: PropState, mood: Mood) {
    use Kind::*;
    match kind {
        CornerSofa => living::corner_sofa(m),
        Fireplace => living::fireplace(m, state),
        DrawingTable => study_kitchen::drawing_table(m),
        GamingDesk => study_kitchen::gaming_desk(m, state),
        KitchenIsland => study_kitchen::kitchen_island(m),
        MicrowaveRack => study_kitchen::microwave_rack(m, state),
        ClawMachine => play_garden::claw_machine(m, state),
        Foosball => play_garden::foosball(m),
        Gazebo => play_garden::gazebo(m),
        BbqGrill => play_garden::bbq_grill(m, state),
        Bonsai => nature_soft::bonsai(m),
        CherryTree => nature_soft::cherry_tree(m),
        StarRug => nature_soft::star_rug(m),
        NeonSign => wall_bath::neon_sign(m, state, mood),
        SaunaBench => wall_bath::sauna_bench(m),
        BathCabinet => wall_bath::bath_cabinet(m, state),
        Tapestry => wall_bath::tapestry(m),
        BulletinBoard => wall_bath::bulletin_board(m),
        SkyMobile => decor_music::sky_mobile(m, state),
        DiscoBall => decor_music::disco_ball(m, state),
        SnowGlobe => decor_music::snow_globe(m),
        ShipModel => decor_music::ship_model(m),
        Harp => decor_music::harp(m),
        Synthesizer => decor_music::synthesizer(m, state),
        RockingHorse => toys_appliances::rocking_horse(m, state),
        Dollhouse => toys_appliances::dollhouse(m),
        WaterDispenser => toys_appliances::water_dispenser(m, state),
        AirPurifier => toys_appliances::air_purifier(m, state),
        Tent => leisure::tent(m),
        YogaMat => leisure::yoga_mat(m),
        _ => {}
    }
}
