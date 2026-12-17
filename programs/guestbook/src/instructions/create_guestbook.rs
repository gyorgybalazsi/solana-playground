use anchor_lang::prelude::*;

use crate::{constants::*, error::GuestbookError, events::GuestbookCreated, state::Guestbook};

#[derive(Accounts)]
pub struct CreateGuestbook<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(
        init,
        payer = owner,
        space = 8 + Guestbook::INIT_SPACE,
        seeds = [GUESTBOOK_SEED, owner.key().as_ref()],
        bump
    )]
    pub guestbook: Account<'info, Guestbook>,
    pub system_program: Program<'info, System>,
}

pub fn handle_create_guestbook(ctx: Context<CreateGuestbook>, title: String) -> Result<()> {
    let title = title.trim().to_string();
    require!(
        !title.is_empty() && title.len() <= MAX_TITLE_LEN,
        GuestbookError::InvalidTitle
    );

    let guestbook = &mut ctx.accounts.guestbook;
    guestbook.owner = ctx.accounts.owner.key();
    guestbook.title = title.clone();
    guestbook.entry_count = 0;
    guestbook.active_entries = 0;
    guestbook.created_at = Clock::get()?.unix_timestamp;
    guestbook.bump = ctx.bumps.guestbook;

    emit!(GuestbookCreated {
        guestbook: guestbook.key(),
        owner: guestbook.owner,
        title,
    });
    Ok(())
}
