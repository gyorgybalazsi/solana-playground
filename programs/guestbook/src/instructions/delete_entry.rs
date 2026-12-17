use anchor_lang::prelude::*;

use crate::{
    constants::*,
    error::GuestbookError,
    events::EntryDeleted,
    state::{Entry, Guestbook},
};

/// Deletes an entry and refunds its rent to the original author.
/// Either the author or the guestbook owner (as moderator) may sign.
#[derive(Accounts)]
pub struct DeleteEntry<'info> {
    pub signer: Signer<'info>,
    #[account(
        mut,
        seeds = [GUESTBOOK_SEED, guestbook.owner.as_ref()],
        bump = guestbook.bump
    )]
    pub guestbook: Account<'info, Guestbook>,
    #[account(
        mut,
        seeds = [ENTRY_SEED, guestbook.key().as_ref(), &entry.index.to_le_bytes()],
        bump = entry.bump,
        has_one = guestbook,
        has_one = author,
        constraint = signer.key() == entry.author || signer.key() == guestbook.owner
            @ GuestbookError::Unauthorized,
        close = author
    )]
    pub entry: Account<'info, Entry>,
    /// CHECK: receives the rent refund; `has_one = author` ties it to the entry.
    #[account(mut)]
    pub author: UncheckedAccount<'info>,
}

pub fn handle_delete_entry(ctx: Context<DeleteEntry>) -> Result<()> {
    let guestbook = &mut ctx.accounts.guestbook;
    guestbook.active_entries = guestbook.active_entries.saturating_sub(1);

    emit!(EntryDeleted {
        guestbook: guestbook.key(),
        entry: ctx.accounts.entry.key(),
        index: ctx.accounts.entry.index,
        deleted_by: ctx.accounts.signer.key(),
    });
    Ok(())
}
