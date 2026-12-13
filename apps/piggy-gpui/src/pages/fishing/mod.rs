pub(crate) mod actions;
pub(crate) mod auto;
mod cast;
pub(crate) mod manual;
pub(crate) mod render;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Gear {
    Spots,
    Rods,
    Auto,
}
