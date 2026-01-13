use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::{TRADE_STATIC_SEED, trade::Trade};

// Trader1 Pubkey, Asset1 Pubkey, Trader2 Pubkey, Asset2 Pubkey, Off-chain ID
// Different functions might be needs for different combination of assets

#[derive(Accounts)]
#[instruction(trader2: Pubkey, asset2: Pubkey, id: u64)]
pub struct InitiateTrade<'info> {
    pub system_program: Program<'info, System>,
    pub token_program: Option<Program<'info, Token>>,
    #[account(mut)]
    pub signer: Signer<'info>,
    #[account(
        mut,
        constraint = mint.is_initialized
        @ ProgramError::UninitializedAccount
    )]
    pub mint: Option<Account<'info, Mint>>,
    #[account(
        mut,
        token::mint = mint,
        token::authority = signer,
    )]
    pub token_account: Option<Account<'info, TokenAccount>>,
    #[account(
        init,
        seeds = [
            TRADE_STATIC_SEED,
            id,
            signer.key().as_ref(),
            mint.key().as_ref(),
            trader2.as_ref(),
            asset2.as_ref(),
        ],
        bump,
        payer = signer,
        space = 8 + Trade::LEN,
    )]
    pub trade: Account<'info, Trade>,
}

pub fn handler(ctx: Context<InitiateTrade>) -> Result<()> {
    msg!("Greetings from: {:?}", ctx.program_id);
    Ok(())
}
