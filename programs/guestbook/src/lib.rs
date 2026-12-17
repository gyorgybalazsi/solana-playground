//! An on-chain guestbook.
//!
//! Anyone can create a guestbook (one per wallet). Anyone can sign any
//! guestbook with a name and a short message; each signature is stored in its
//! own PDA account and paid for by the signer. An entry can be deleted by its
//! author or by the guestbook's owner, and the rent goes back to the author.

pub mod constants;
pub mod error;
pub mod events;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

declare_id!("5pjqe7idWMCFVkwEheDCXgkgexwJnoNaU3CSikiFQGLk");

#[program]
pub mod guestbook {
    use super::*;

    /// Create the caller's guestbook.
    pub fn create_guestbook(ctx: Context<CreateGuestbook>, title: String) -> Result<()> {
        handle_create_guestbook(ctx, title)
    }

    /// Add a signed entry to a guestbook.
    pub fn sign_guestbook(
        ctx: Context<SignGuestbook>,
        name: String,
        message: String,
    ) -> Result<()> {
        handle_sign_guestbook(ctx, name, message)
    }

    /// Delete an entry (author or guestbook owner only).
    pub fn delete_entry(ctx: Context<DeleteEntry>) -> Result<()> {
        handle_delete_entry(ctx)
    }
}
