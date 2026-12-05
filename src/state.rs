use crate::*;
use alloc::string::String;
use hashbrown::HashMap;

type ID = String;

#[derive(Default, Clone)]
pub struct State {
    pub room: ID,
    pub pos_x: u8,
    pub pos_y: u8,
    pub avatar: ID,
    pub palette: ID,
    pub end: bool,

    pub inventory: Inventory,
    pub vars: Vars,
    /// State of progression through lists ("cycle" and "sequence" tags).
    ///
    /// Keys are hashes, values are the next item in the list to be selected.
    pub lists: HashMap<u32, u8>,
    pub effect: TextEffect,
    pub seed: u32,
}
