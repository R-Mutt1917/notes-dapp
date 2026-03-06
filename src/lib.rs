use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;
pub mod constants;
pub mod errors;

use instructions::*;

declare_id!("2K4T9hiV5Y5Xvp39dor2pQmLSRKQbT1eKvsK8VZmpaYW");

#[program]
pub mod notes_dapp {

    use super::*;

    pub fn create_note(
        ctx: Context<CreateNote>,
        title: String,
        content: String,
    ) -> Result<()> {
        instructions::create_note::handler(ctx, title, content)
    }

    pub fn update_note(
        ctx: Context<UpdateNote>,
        _title: String,
        content: String,
    ) -> Result<()> {
        instructions::update_note::handler(ctx, content)
    }

    pub fn delete_note(ctx: Context<DeleteNote>) -> Result<()> {
        instructions::delete_note::handler(ctx)
    }
}