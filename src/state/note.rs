use anchor_lang::prelude::*;

// tamaño máximo permitido
pub const MAX_TITLE_LENGTH: usize = 50;
pub const MAX_CONTENT_LENGTH: usize = 200;

#[account]
pub struct NoteAccount {
    pub owner: Pubkey,
    pub title: String,
    pub content: String,
}

// espacio total que ocupará la cuenta
impl NoteAccount {
    pub const INIT_SPACE: usize =
        8 + // discriminator
        32 + // owner
    4 + MAX_TITLE_LENGTH + // title
    4 + MAX_CONTENT_LENGTH; // content
}