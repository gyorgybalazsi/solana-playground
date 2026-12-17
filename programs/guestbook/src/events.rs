use anchor_lang::prelude::*;

#[event]
pub struct GuestbookCreated {
    pub guestbook: Pubkey,
    pub owner: Pubkey,
    pub title: String,
}

#[event]
pub struct GuestbookSigned {
    pub guestbook: Pubkey,
    pub entry: Pubkey,
    pub author: Pubkey,
    pub index: u64,
    pub name: String,
    pub message: String,
}

#[event]
pub struct EntryDeleted {
    pub guestbook: Pubkey,
    pub entry: Pubkey,
    pub index: u64,
    pub deleted_by: Pubkey,
}
