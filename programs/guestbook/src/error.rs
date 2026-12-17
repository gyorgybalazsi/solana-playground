use anchor_lang::prelude::*;

#[error_code]
pub enum GuestbookError {
    #[msg("Title must be between 1 and 64 bytes")]
    InvalidTitle,
    #[msg("Name must be between 1 and 32 bytes")]
    InvalidName,
    #[msg("Message must be between 1 and 280 bytes")]
    InvalidMessage,
    #[msg("Only the entry's author or the guestbook owner can delete it")]
    Unauthorized,
}
