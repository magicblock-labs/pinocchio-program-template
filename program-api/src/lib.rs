#![no_std]

pub mod error;
pub mod state;
pub mod program {
    pinocchio_pubkey::declare_id!("5iC4wKZizyxrKh271Xzx3W4Vn2xUyYvSGHeoB2mdw5HA");
}

/// Instruction discriminators.
pub mod instruction {
    /// 0 - : print hello world
    pub const HELLO_WORLD: u8 = 0;
}
