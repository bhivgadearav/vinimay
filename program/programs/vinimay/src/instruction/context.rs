use crate::state::{GlobalInfo, SellerInfo};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Initialize<'info> {
    pub system_program: Program<'info, System>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
           init,
           seeds = [GLOBAL_INFO_STATIC_SEED],
           bump,
           payer = signer,
           space = 8 + GlobalInfo::LEN,
       )]
    pub global_info: Account<'info, GlobalInfo>,
}
