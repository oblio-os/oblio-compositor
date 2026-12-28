//! How tiles divide a room. It's a tree of pairs, and it knows windows only by their numbers. `tile.rs` is the tree, `space.rs` what there
//! is to divide and how small each part may get, `tidy.rs` keeps what's empty in order, `pull.rs` moves the lines, `exact.rs` puts a
//! window exactly somewhere, and `squeeze.rs` makes room for one.

mod exact;
mod pull;
mod space;
mod squeeze;
mod tidy;
mod tile;
mod tiles;

pub(crate) use pull::Pull;
pub(crate) use space::{Sharers, Sharing, Space};
pub(crate) use tile::Tile;
pub(crate) use tiles::Tiles;
