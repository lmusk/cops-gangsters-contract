use anchor_lang::prelude::*;

declare_id!("7zAtSEn5y1r2Sgs1rTAmM2sXEwKfzvfH6UkFtzAd2RR4");

#[program]
pub mod cops_vs_gangster {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let game_state = &mut ctx.accounts.game_state;
        game_state.admin = *ctx.accounts.admin.key;
        game_state.jackpot = 0;
        game_state.round_pool = 0;
        game_state.winners = vec![];
        game_state.betted_users = vec![];

        Ok(())
    }

    pub fn place_bet(ctx: Context<PlaceBet>, amount: u64, choice: u8) -> Result<()> {
        // Extract the immutable data (key and account info) first
        let game_state_key = ctx.accounts.game_state.key();
        let game_state_account_info = ctx.accounts.game_state.to_account_info();

        // Validate choice
        if choice != 0 && choice != 1 {
            return Err(ErrorCode::InvalidChoice.into());
        }

        // Perform the transfer
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &ctx.accounts.user.key(),
            &game_state_key,
            amount,
        );

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[ctx.accounts.user.to_account_info(), game_state_account_info],
        )?;

        // Now perform the mutable borrow to update the game state
        let game_state = &mut ctx.accounts.game_state;
        game_state.round_pool += amount;
        game_state.betted_users.push(*ctx.accounts.user.key);
        game_state
            .winners
            .push((*ctx.accounts.user.key, amount, choice));

        Ok(())
    }

    pub fn check_result(ctx: Context<CheckResult>) -> Result<()> {
        // Ensure only the admin can call this function
        require!(
            ctx.accounts.admin.key() == ctx.accounts.game_state.admin,
            ErrorCode::Unauthorized
        );

        // **Step 1: Extract all required immutable fields before mutable access**
        let game_state_key = ctx.accounts.game_state.key();
        let game_state_account_info = ctx.accounts.game_state.to_account_info();
        let admin_pubkey = ctx.accounts.game_state.admin;

        // **Step 2: Mutably borrow the game_state and perform the logic**
        let game_state = &mut ctx.accounts.game_state;

        let blockhash = ctx.accounts.clock.unix_timestamp;
        let result = (blockhash.to_be_bytes()[0] % 2) as u8;

        // Calculate total winners' amount
        let total_winners: u64 = game_state
            .winners
            .iter()
            .filter(|(_, _, choice)| *choice == result)
            .map(|(_, amount, _)| amount)
            .sum();

        // Iterate through winners and handle transfers
        for (user, amount, choice) in &game_state.winners {
            if *choice == result {
                let win_amount = (amount * 95) / total_winners;
                let ix = anchor_lang::solana_program::system_instruction::transfer(
                    &game_state_key, // Use the stored key
                    user,
                    win_amount,
                );

                anchor_lang::solana_program::program::invoke(
                    &ix,
                    &[game_state_account_info.clone()], // Use the stored account info
                )?;
            }
        }

        // Admin fee and jackpot calculation
        let admin_fee = (game_state.round_pool * 3) / 100;
        let jackpot_amount = (game_state.round_pool * 2) / 100;

        let ix_admin = anchor_lang::solana_program::system_instruction::transfer(
            &game_state_key, // Use the stored key
            &admin_pubkey,   // Use the stored admin key
            admin_fee,
        );

        anchor_lang::solana_program::program::invoke(
            &ix_admin,
            &[
                game_state_account_info.clone(), // Use the stored account info
                ctx.accounts.admin.to_account_info(),
            ],
        )?;

        // Update game_state after all transfers
        game_state.jackpot += jackpot_amount;
        game_state.round_pool = 0;
        game_state.winners.clear();

        Ok(())
    }

    pub fn claim_jackpot(ctx: Context<ClaimJackpot>) -> Result<()> {
        // Ensure only the admin can call this function
        require!(
            ctx.accounts.user.key() == ctx.accounts.game_state.admin,
            ErrorCode::Unauthorized
        );

        // Extract the immutable data first
        let game_state_key = ctx.accounts.game_state.key();
        let jackpot_amount = ctx.accounts.game_state.jackpot; // Immutable borrow
        let betted_users = &ctx.accounts.game_state.betted_users; // Immutable borrow

        // Ensure there are betted users to claim the jackpot
        if betted_users.is_empty() {
            return Err(ErrorCode::NoBettedUsers.into());
        }

        // Get the current blockhash to use for randomness
        let blockhash = ctx.accounts.clock.unix_timestamp;

        // Select a random index from the betted_users array
        let random_index = (blockhash as usize) % betted_users.len();

        // Retrieve the randomly selected user
        let selected_user = betted_users[random_index];

        // Transfer the jackpot to the selected user
        let ix = anchor_lang::solana_program::system_instruction::transfer(
            &game_state_key,
            &selected_user,
            jackpot_amount,
        );

        anchor_lang::solana_program::program::invoke(
            &ix,
            &[
                ctx.accounts.game_state.to_account_info(),
                ctx.accounts.user.to_account_info(),
            ],
        )?;

        // Now we can mutably borrow game_state to reset the jackpot and clear users
        let game_state = &mut ctx.accounts.game_state;
        game_state.jackpot = 0;
        game_state.betted_users.clear();

        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(init, payer = admin, space = 8 + 32 + 8 + 8 + 8 + 8)]
    pub game_state: Account<'info, GameState>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[account]
pub struct GameState {
    pub admin: Pubkey,
    pub jackpot: u64,
    pub round_pool: u64,
    pub winners: Vec<(Pubkey, u64, u8)>,
    pub betted_users: Vec<Pubkey>,
}

#[derive(Accounts)]
pub struct PlaceBet<'info> {
    #[account(mut)]
    pub game_state: Account<'info, GameState>,
    #[account(mut)]
    pub user: Signer<'info>,
}

#[error_code]
pub enum ErrorCode {
    #[msg("Invalid choice, must be 0 or 1.")]
    InvalidChoice,
    #[msg("Invalid user, cannot claim jackpot.")]
    InvalidUser,
    #[msg("No users have placed bets for this week.")]
    NoBettedUsers,
    #[msg("Unauthorized: Only the admin can perform this action.")]
    Unauthorized,
}

#[derive(Accounts)]
pub struct ClaimJackpot<'info> {
    #[account(mut)]
    pub game_state: Account<'info, GameState>,
    #[account(mut)]
    pub user: Signer<'info>,
    pub clock: Sysvar<'info, Clock>,
}

#[derive(Accounts)]
pub struct CheckResult<'info> {
    #[account(mut)]
    pub game_state: Account<'info, GameState>,
    #[account(mut)]
    pub admin: Signer<'info>,
    pub clock: Sysvar<'info, Clock>,
}