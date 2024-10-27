use anchor_lang::prelude::*;
use anchor_spl::token::{self, Transfer};

use crate::state::error::ErrorCode;

pub fn winner_handler(
    ctx: Context<Winner>,
    round_id: u64
) -> Result<()> {

    let blockhash = ctx.accounts.clock.unix_timestamp;
    let result = (blockhash.to_be_bytes()[0] % 2) as u8;

    msg!(
        "CheckWinner: round_id={}, winner={}, timestamp={}",
        round_id,
        winner,
        Clock::get()?.unix_timestamp
    );

    Ok(())
}

#[derive(Accounts)]
pub struct Winner<'info> {
    /// CHECK: This is not dangerous because we don't read or write from this account
    pub player: Signer<'info>,

    pub clock: Sysvar<'info, Clock>,
}
