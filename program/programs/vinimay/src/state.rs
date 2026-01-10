use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Debug)]
pub enum ItemType {
    SOL, // Native Solana
    SPL, // SPL Tokens (Token Program)
    SPL2022, // SPL Tokens (Token 2022 Program)
    NFT, // Non-Fungible Tokens (NFTs)
}

pub const GLOBAL_INFO_STATIC_SEED: &[u8] = b"global_info";

#[account]
pub struct GlobalInfo {
    pub is_initialized: bool, // 1 Byte
    pub admin: Pubkey,        // 32 Bytes
}

impl GlobalInfo {
    pub const LEN: usize = 1 + 32;
}

#[account]
pub struct Trade {
    pub is_initialized: bool, // 1 Byte
    pub trader1: Pubkey,
    pub asset1Type: ItemType,
    pub asset1Amount: u64,
    pub trader2: Pubkey,
    pub asset2Type: ItemType,
    pub asset2Amount: u64,
    pub is_completed: bool, // 1 Byte
}
