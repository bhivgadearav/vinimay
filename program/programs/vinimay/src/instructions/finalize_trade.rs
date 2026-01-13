use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct FinalizeTrade<'info> {
    pub system_program: Program<'info, System>,
    #[account(mut)]
    pub signer: Signer<'info>,
}

pub fn handler(ctx: Context<FinalizeTrade>) -> Result<()> {
    msg!("Greetings from: {:?}", ctx.program_id);
    Ok(())
}
