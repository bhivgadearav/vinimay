use anchor_lang::prelude::*;

#[account]
pub struct GlobalInfo {
    pub is_initialized: bool, // 1 Byte
    pub admin: Pubkey,        // 32 Bytes
}

impl GlobalInfo {
    pub const LEN: usize = 1 + 32;
}
