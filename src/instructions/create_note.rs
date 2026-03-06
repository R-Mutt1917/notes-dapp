use anchor_lang::prelude::*;

use crate::state::note::NoteAccount;
use crate::constants::*;
use crate::errors::*;

#[derive(Accounts)]
#[instruction(title: String)]
pub struct CreateNote<'info> {

    #[account(
        init,
        payer = owner,
        space = NoteAccount::INIT_SPACE,
        seeds = [NOTE_SEED, owner.key().as_ref(), title.as_bytes()],
        bump
    )]
    pub note: Account<'info, NoteAccount>,

    #[account(mut)]
    pub owner: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<CreateNote>,
    title: String,
    content: String,
) -> Result<()> {

    // validaciones
    require!(
        title.len() <= MAX_TITLE_LENGTH,
        NoteError::TitleTooLong
    );

    require!(
        content.len() <= MAX_CONTENT_LENGTH,
        NoteError::ContentTooLong
    );

    let note = &mut ctx.accounts.note;

    note.owner = ctx.accounts.owner.key();
    note.title = title;
    note.content = content;

    Ok(())
}