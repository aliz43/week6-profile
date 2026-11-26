use anchor_lang::prelude::*;

declare_id!("11111111111111111111111111111111");

#[program]
pub mod profile_pda {
    use super::*;

    pub fn init_profile(ctx: Context<InitProfile>, username: String) -> Result<()> {
        require!(username.len() <= 32, ProfileError::UsernameTooLong);

        let profile = &mut ctx.accounts.profile;
        profile.authority = ctx.accounts.authority.key();
        profile.username = username;
        profile.bump = ctx.bumps.profile;
        Ok(())
    }

    pub fn update_profile(ctx: Context<UpdateProfile>, username: String) -> Result<()> {
        require!(username.len() <= 32, ProfileError::UsernameTooLong);

        let profile = &mut ctx.accounts.profile;
        profile.username = username;
        Ok(())
    }
}

#[derive(Accounts)]
pub struct InitProfile<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    #[account(
        init,
        payer = authority,
        space = 8 + ProfileState::INIT_SPACE,
        seeds = [b"profile", authority.key().as_ref()],
        bump
    )]
    pub profile: Account<'info, ProfileState>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateProfile<'info> {
    pub authority: Signer<'info>,

    #[account(
        mut,
        has_one = authority,
        seeds = [b"profile", authority.key().as_ref()],
        bump = profile.bump
    )]
    pub profile: Account<'info, ProfileState>,
}

#[account]
#[derive(InitSpace)]
pub struct ProfileState {
    pub authority: Pubkey,
    #[max_len(32)]
    pub username: String,
    pub bump: u8,
}

#[error_code]
pub enum ProfileError {
    #[msg("Username cannot exceed 32 characters")]
    UsernameTooLong,
}
