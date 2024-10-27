use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Given token amount zero")]
    ZeroTradingTokens,
}
