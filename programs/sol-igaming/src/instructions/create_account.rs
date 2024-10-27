use anchor_lang::prelude::*;
use anchor_spl::token_interface;

#[derive(Accounts)]
pub struct CreateAccount<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,

    /// CHECK: This is not dangerous because we don't read or write from this account
    #[account(
        seeds = [b"pool", token.key().as_ref()],
        bump,
    )]
    pub pda: AccountInfo<'info>,

    pub token: Box<InterfaceAccount<'info, token_interface::Mint>>,

    #[account(
        init,
        payer = creator,
        token::mint = token,
        token::authority = pda,
        token::token_program = token_program,
    )]
    pub token_for_pda: Box<InterfaceAccount<'info, token_interface::TokenAccount>>,

    pub token_program: Interface<'info, token_interface::TokenInterface>,
    pub system_program: Program<'info, System>,
}

pub fn create_account_handler(_ctx: Context<CreateAccount>) -> Result<()> {
    Ok(())
}
