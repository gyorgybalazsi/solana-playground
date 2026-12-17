use anchor_lang::prelude::*;

use crate::constants::*;

/// A guestbook owned by one wallet. Anyone can sign it.
#[account]
#[derive(InitSpace)]
pub struct Guestbook {
    /// Wallet that created the guestbook. It can moderate (delete) entries.
    pub owner: Pubkey,
    /// Human-readable title.
    #[max_len(MAX_TITLE_LEN)]
    pub title: String,
    /// Total number of entries ever signed. Also the index of the next entry,
    /// so deleted entries never free up an index.
    pub entry_count: u64,
    /// Number of entries that currently exist (signed minus deleted).
    pub active_entries: u64,
    /// Unix timestamp of creation.
    pub created_at: i64,
    pub bump: u8,
}

/// One signature in a guestbook, stored in its own account.
#[account]
#[derive(InitSpace)]
pub struct Entry {
    /// The guestbook this entry belongs to.
    pub guestbook: Pubkey,
    /// Wallet that signed (and paid rent for) this entry.
    pub author: Pubkey,
    /// Position of this entry in the guestbook, starting at 0.
    pub index: u64,
    /// Display name chosen by the author.
    #[max_len(MAX_NAME_LEN)]
    pub name: String,
    /// The message itself.
    #[max_len(MAX_MESSAGE_LEN)]
    pub message: String,
    /// Unix timestamp of signing.
    pub created_at: i64,
    pub bump: u8,
}
