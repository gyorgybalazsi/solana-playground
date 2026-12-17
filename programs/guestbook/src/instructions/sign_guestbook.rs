use anchor_lang::prelude::*;

use crate::{
    constants::*,
    error::GuestbookError,
    events::GuestbookSigned,
    state::{Entry, Guestbook},
};

#[derive(Accounts)]
pub struct SignGuestbook<'info> {
    #[account(mut)]
    pub author: Signer<'info>,
    #[account(
        mut,
        seeds = [GUESTBOOK_SEED, guestbook.owner.as_ref()],
        bump = guestbook.bump
    )]
    pub guestbook: Account<'info, Guestbook>,
    #[account(
        init,
        payer = author,
        space = 8 + Entry::INIT_SPACE,
        seeds = [
            ENTRY_SEED,
            guestbook.key().as_ref(),
            &guestbook.entry_count.to_le_bytes()
        ],
        bump
    )]
    pub entry: Account<'info, Entry>,
    pub system_program: Program<'info, System>,
}

pub fn handle_sign_guestbook(
    ctx: Context<SignGuestbook>,
    name: String,
    message: String,
) -> Result<()> {
    let name = name.trim().to_string();
    let message = message.trim().to_string();
    require!(
        !name.is_empty() && name.len() <= MAX_NAME_LEN,
        GuestbookError::InvalidName
    );
    require!(
        !message.is_empty() && message.len() <= MAX_MESSAGE_LEN,
        GuestbookError::InvalidMessage
    );

    let guestbook = &mut ctx.accounts.guestbook;
    let index = guestbook.entry_count;

    let entry = &mut ctx.accounts.entry;
    entry.guestbook = guestbook.key();
    entry.author = ctx.accounts.author.key();
    entry.index = index;
    entry.name = name.clone();
    entry.message = message.clone();
    entry.created_at = Clock::get()?.unix_timestamp;
    entry.bump = ctx.bumps.entry;

    guestbook.entry_count = index.checked_add(1).unwrap();
    guestbook.active_entries = guestbook.active_entries.checked_add(1).unwrap();

    emit!(GuestbookSigned {
        guestbook: guestbook.key(),
        entry: entry.key(),
        author: entry.author,
        index,
        name,
        message,
    });
    Ok(())
}
