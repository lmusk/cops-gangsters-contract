use anchor_lang::prelude::*;
use anchor_spl::token::{
    self, 
    Transfer
};

#[derive(Accounts)]
pub struct Bet<'info> {
    /// CHECK: This is not dangerous because we don't read or write from this account
    pub player: Signer<'info>,

    #[account(token::token_program = token_program)]
    pub token_mint: Box<InterfaceAccount<'info, token_interface::Mint>>,

    /// CHECK: This is not dangerous because we don't read or write from this account
    #[account(
        seeds = [b"pool", token.key().as_ref()],
        bump,
    )]
    pub pda: AccountInfo<'info>,

    #[account(
        mut,
        token_mint::authority = player,
        token_mint::mint = token_for_player.mint,
        token_mint::token_program = token_program
    )]
    pub token_for_player: Box<InterfaceAccount<'info, token_interface::TokenAccount>>,

    #[account(
        mut,
        token_mint::authority = pda,
        token_mint::mint = token_for_admin.mint,
        token_mint::token_program = token_program
    )]
    pub token_for_admin: Box<InterfaceAccount<'info, token_interface::TokenAccount>>,

    pub token_program: Interface<'info, token_interface::TokenInterface>,
}