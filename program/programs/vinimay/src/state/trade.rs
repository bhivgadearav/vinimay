use anchor_lang::prelude::*;

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Debug)]
pub enum AssetType {
    SOL, // Native Solana
    SPL, // SPL Tokens (Token Program)
    SPL2022, // SPL Tokens (Token 2022 Program)
    NFT, // Non-Fungible Tokens (NFTs)
}

#[account]
pub struct Trade {
    pub is_initialized: bool, // 1 Byte
    pub trader1: Pubkey, // 32 Bytes
    pub asset1: Pubkey, // 32 Bytes
    pub asset1_type: AssetType, // 4 Bytes
    pub asset1_amount: u64, // 64 / 8 = 8 Bytes
    pub has_trader1_finalized: bool, // 1 Byte
    pub trader2: Pubkey, // 32 Bytes
    pub asset2: Pubkey, // 32 Bytes
    pub asset2_type: AssetType, // 4 Bytes
    pub asset2_amount: u64, // 64 / 8 = 8 Bytes
    pub has_trader2_finalized: bool, // 1 Byte
}

impl Trade {
    pub const LEN: usize = 1 + 32 + 32 + 4 + 8 + 1 + 32 + 32 + 4 + 8 + 1;
}
