use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer};

use crate::state::{
    error::ErrorCode,
    bet::Bet,
};

pub fn payout_handler(
    ctx: Context<Bet>,
    round_id: u64,
    token_amount: u64,
) -> Result<()> {

    if token_amount == 0 {
        return err!(ErrorCode::ZeroTradingTokens);
    }

    msg!(
        "Instruction Place bet {}, {}, {}",
        ctx.accounts.player.key(), round_id, token_amount
    );

    let cpi_accounts = Transfer {
        from: ctx.accounts.token_for_admin.to_account_info(),
        to: ctx.accounts.token_for_player.to_account_info(),
        authority: ctx.accounts.pda.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new(cpi_program, cpi_accounts);

    token::transfer(cpi_ctx, token_amount)?;

    msg!(
        "PlaceBet: round_id={}, player={}, token_amount={}, timestamp={}",
        round_id,
        ctx.accounts.token_for_player.owner,
        token_amount,
        Clock::get()?.unix_timestamp
    );

    Ok(())
}

