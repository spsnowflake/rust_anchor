use anchor_lang::prelude::*;

// This is your program's public key and it will update
// automatically when you build the project.
declare_id!("6UEz4taQhu63q8gTR6uTjFdBfeMkGdjwNErMv69VGUoT");

#[program]
mod hello_anchor {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let new_account = &mut ctx.accounts.new_account;
        // 初始化 count = 0
        new_account.count = 0; 
        msg!("Initialized! Count is: {}", new_account.count);
        Ok(())
    }

    pub fn increment(ctx: Context<Increment>) -> Result<()> {
        ctx.accounts.new_account.count += 1;
        msg!("Incremented! Count is: {}", ctx.accounts.new_account.count);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize<'info> {

    #[account(init, payer = signer, space = 8 + 8,seeds=[b"account",signer.key.as_ref()],bump)]
    pub new_account: Account<'info, NewAccount>,

    #[account(mut)]
    pub signer: Signer<'info>,

    pub system_program: Program<'info, System>,

}

// 用于 increment 的上下文（不需要 init，只需要 mut 修改权限）
#[derive(Accounts)]
pub struct Increment<'info> {
    #[account(
        mut, 
        seeds = [b"account", signer.key.as_ref()], 
        bump
    )]
    pub new_account: Account<'info, NewAccount>,

    pub signer: Signer<'info>,
}

#[account]
pub struct NewAccount {
    pub count: u64
}