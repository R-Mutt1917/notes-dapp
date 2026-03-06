use anchor_lang::prelude::*;

use crate::state::note::NoteAccount;
use crate::constants::*;
use crate::errors::*;

#[derive(Accounts)]
pub struct UpdateNote<'info> {

    #[account(
        mut,
        seeds = [NOTE_SEED, owner.key().as_ref(), note.title.as_bytes()],
        bump,
        has_one = owner
    )]
    pub note: Account<'info, NoteAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn handler(
    ctx: Context<UpdateNote>,
    content: String,
) -> Result<()> {

    require!(
        content.len() <= MAX_CONTENT_LENGTH,
        NoteError::ContentTooLong
    );

    let note = &mut ctx.accounts.note;

    note.content = content;

    Ok(())
}