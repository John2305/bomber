//! Rebuild the optional scenery from the repository root.
#[path = "../../tools/voxel/maps/mod.rs"]
mod maps;
fn main() {
    let id = std::env::args().nth(1).expect("Pass a board ID");
    maps::build(&id);
}
