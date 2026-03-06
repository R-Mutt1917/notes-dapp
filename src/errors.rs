use anchor_lang::prelude::*;

#[error_code]
pub enum NoteError {

    #[msg("Title too long")]
    TitleTooLong,

    #[msg("Content too long")]
    ContentTooLong,

    #[msg("Unauthorized")]
    Unauthorized,
}