#![allow(unused_imports)]

use anchor_lang::prelude::*;

use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
        close_account, transfer_checked, CloseAccount, Mint, TokenAccount, TokenInterface,
        TransferChecked,
    },
};

use crate::Escrow;

#[derive(Accounts)]
pub struct Take<'info> {
    //  TODO: Implement Take Accounts
    #[account(mut)]
    pub taker: Signer<'info>,

    #[account(mut)]
    pub maker: SystemAccount<'info>,
    #[account(
        mint::token_program = token_program,
        constraint = mint_a.key() ==escrow.mint_a
    )]
    pub mint_a: InterfaceAccount<'info, Mint>,
    #[account(
        mint::token_program = token_program,
        constraint = mint_b.key() == escrow.mint_b
    )]
    pub mint_b: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        close = taker,
        seeds = [b"escrow", maker.key().as_ref(), escrow.seed.to_le_bytes().as_ref()], // I need to add seed - from escrow account struct
        bump = escrow.bump
    )]
    pub escrow: Account<'info, Escrow>,
    #[account(
        mut,
        associated_token::mint = mint_a,
        associated_token::authority = escrow,
        associated_token::token_program = token_program
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_b,
        associated_token::authority = maker,
        associated_token::token_program = token_program
    )]
    pub maker_ata_b: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_a,
        associated_token::authority = taker,
        associated_token::token_program = token_program
    )]
    pub taker_ata_a: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = mint_b,
        associated_token::authority = taker,
        associated_token::token_program = token_program
    )]
    pub taker_ata_b: InterfaceAccount<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>

}

impl<'info> Take<'info> {
    //  TODO: Implement Take Instruction
    //  Includes Deposit, Withdraw and Close Vault

    pub fn deposit(&mut self) -> Result<()>{
        let amount = self.escrow.receive;
        let cpi_context = CpiContext::new(self.token_program.to_account_info(), TransferChecked{
            from: self.taker_ata_b.to_account_info(),
            to: self.maker_ata_b.to_account_info(),
            mint: self.mint_b.to_account_info(),
            authority: self.taker.to_account_info()
        });

        transfer_checked(cpi_context, amount, self.mint_b.decimals)?;
        Ok(())
    }

    pub fn withdraw_and_close_vault(&mut self) -> Result<()>{
        let amount = self.vault.amount;
        let maker_key = self.maker.key();
        let binding = self.escrow.seed.to_le_bytes();

        let signer_seeds: &[&[&[u8]]] = &[&[b"escrow", maker_key.as_ref(), binding.as_ref(), &[self.escrow.bump]]];

        let cpi_context = CpiContext::new_with_signer(self.token_program.to_account_info(), 
        TransferChecked {
            authority: self.escrow.to_account_info(),
            mint: self.mint_a.to_account_info(),
            from: self.vault.to_account_info(),
            to: self.taker_ata_a.to_account_info(),
        
        }, signer_seeds);
        transfer_checked(cpi_context, amount, self.mint_a.decimals)?;

        let close_cpi_context = CpiContext::new_with_signer(
            self.token_program.to_account_info(),
            CloseAccount {
                account: self.vault.to_account_info(),
                destination: self.taker.to_account_info(),
                authority: self.escrow.to_account_info()
            }, signer_seeds
        );

        close_account(close_cpi_context)

    }
}
