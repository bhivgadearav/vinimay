use anchor_lang::prelude::*;

use crate::{GLOBAL_INFO_STATIC_SEED, global_info::GlobalInfo};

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

pub fn handler(ctx: Context<Initialize>) -> Result<()> {
    let global_info = &mut ctx.accounts.global_info;
    global_info.is_initialized = true;
    global_info.admin = *ctx.accounts.signer.key;
    Ok(())
}
