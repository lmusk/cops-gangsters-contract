use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;

pub use instructions::*;
pub use state::*;

declare_id!("54eqc8M6i4ChM8hrG1ifVdLAuMjVicUHWAAhkGfhKuXp");

#[program]
pub mod sol_gaming {
    use super::*;

    pub fn create_account(ctx: Context<CreateAccount>) -> Result<()> {
        create_account_handler(ctx)
    }

    pub fn place_bet(ctx: Context<Bet>, round_id: u64, token_amount: u64) -> Result<()> {
        place_bet_handler(ctx, round_id, token_amount)
    }

    pub fn winner(ctx: Context<Winner>, round_id: u64) -> Result<()> {
        winner_handler(ctx, round_id)
    }

    pub fn payout(ctx: Context<Bet>, round_id: u64, token_amount: u64) -> Result<()> {
        payout_handler(ctx, round_id, token_amount)
    }
}