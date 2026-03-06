use anchor_lang::prelude::*;

use crate::state::note::NoteAccount;
use crate::constants::*;

#[derive(Accounts)]
pub struct DeleteNote<'info> {

    #[account(
        mut,
        seeds = [NOTE_SEED, owner.key().as_ref(), note.title.as_bytes()],
        bump,
        has_one = owner,
        close = owner
    )]
    pub note: Account<'info, NoteAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,
}

pub fn handler(_ctx: Context<DeleteNote>) -> Result<()> {

    Ok(())
}