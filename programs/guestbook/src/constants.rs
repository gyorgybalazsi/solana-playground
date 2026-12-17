use anchor_lang::prelude::*;

/// Seed prefix for a guestbook PDA: `["guestbook", owner]`.
#[constant]
pub const GUESTBOOK_SEED: &[u8] = b"guestbook";

/// Seed prefix for an entry PDA: `["entry", guestbook, index (u64 LE)]`.
#[constant]
pub const ENTRY_SEED: &[u8] = b"entry";

/// Maximum length of a guestbook title, in bytes.
pub const MAX_TITLE_LEN: usize = 64;

/// Maximum length of a signer's display name, in bytes.
pub const MAX_NAME_LEN: usize = 32;

/// Maximum length of a guestbook message, in bytes.
pub const MAX_MESSAGE_LEN: usize = 280;
