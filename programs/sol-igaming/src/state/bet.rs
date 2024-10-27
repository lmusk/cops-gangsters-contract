use anchor_lang::prelude::*;
use anchor_spl::token_interface;

#[derive(Accounts)]
pub struct Bet<'info> {
    /// CHECK: This is not dangerous because we don't read or write from this account
    pub player: Signer<'info>,

    /// CHECK: This is not dangerous because we don't read or write from this account
    #[account(
        seeds = [b"pool", token.key().as_ref()],
        bump,
    )]
    pub pda: AccountInfo<'info>,

    #[account(token::token_program = token_program)]
    pub token: Box<InterfaceAccount<'info, token_interface::Mint>>,

    #[account(
        mut,
        token::authority = player,
        token::mint = token_for_player.mint
    )]
    pub token_for_player: Box<InterfaceAccount<'info, token_interface::TokenAccount>>,

    #[account(
        mut,
        token::authority = pda,
        token::mint = token_for_admin.mint
    )]
    pub token_for_admin: Box<InterfaceAccount<'info, token_interface::TokenAccount>>,

    pub token_program: Interface<'info, token_interface::TokenInterface>,
}
