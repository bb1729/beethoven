#![no_std]

use {
    beethoven_core::Deposit,
    core::mem::MaybeUninit,
    solana_account_view::AccountView,
    solana_address::Address,
    solana_instruction_view::{
        cpi::{invoke_signed, Signer},
        InstructionAccount, InstructionView,
    },
    solana_program_error::{ProgramError, ProgramResult},
};

pub const MARGINFI_PROGRAM_ID: Address = Address::new_from_array([0u8; 32]);
pub const LENDING_ACCOUNT_DEPOSIT_DISCRIMINATOR: [u8; 8] = [171, 94, 235, 103, 82, 64, 212, 140];

pub struct Marginfi;

pub struct MarginfiDepositAccounts<'info> {
    pub marginfi_program: &'info AccountView,
    pub marginfi_group: &'info AccountView,
    pub marginfi_account: &'info AccountView,
    pub signer: &'info AccountView,
    pub bank: &'info AccountView,
    pub signer_token_account: &'info AccountView,
    pub bank_liquidity_vault: &'info AccountView,
    pub token_program: &'info AccountView,
}

impl<'info> TryFrom<&'info [AccountView]> for MarginfiDepositAccounts<'info> {
    type Error = ProgramError;

    fn try_from(accounts: &'info [AccountView]) -> Result<Self, Self::Error> {
        if accounts.len() < 8 {
            return Err(ProgramError::NotEnoughAccountKeys);
        }

        let [marginfi_program, marginfi_group, marginfi_account, signer, bank, signer_token_account, bank_liquidity_vault, token_program, ..] =
            accounts
        else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        Ok(Self {
            marginfi_program,
            marginfi_group,
            marginfi_account,
            signer,
            bank,
            signer_token_account,
            bank_liquidity_vault,
            token_program,
        })
    }
}

impl<'info> Deposit<'info> for Marginfi {
    type Accounts = MarginfiDepositAccounts<'info>;

    fn deposit_signed(
        ctx: &MarginfiDepositAccounts<'info>,
        amount: u64,
        signer_seeds: &[Signer],
    ) -> ProgramResult {
        let accounts = [
            InstructionAccount::readonly(ctx.marginfi_group.address()),
            InstructionAccount::writable(ctx.marginfi_account.address()),
            InstructionAccount::writable_signer(ctx.signer.address()),
            InstructionAccount::writable(ctx.bank.address()),
            InstructionAccount::writable(ctx.signer_token_account.address()),
            InstructionAccount::writable(ctx.bank_liquidity_vault.address()),
            InstructionAccount::readonly(ctx.token_program.address()),
        ];

        let account_infos = [
            ctx.marginfi_group,
            ctx.marginfi_account,
            ctx.signer,
            ctx.bank,
            ctx.signer_token_account,
            ctx.bank_liquidity_vault,
            ctx.token_program,
        ];

        let mut instruction_data = MaybeUninit::<[u8; 18]>::uninit();
        unsafe {
            let ptr = instruction_data.as_mut_ptr() as *mut u8;
            core::ptr::copy_nonoverlapping(LENDING_ACCOUNT_DEPOSIT_DISCRIMINATOR.as_ptr(), ptr, 8);
            core::ptr::copy_nonoverlapping(amount.to_le_bytes().as_ptr(), ptr.add(8), 8);
            core::ptr::write_bytes(ptr.add(16), 0, 2);
        }

        let deposit_ix = InstructionView {
            program_id: &MARGINFI_PROGRAM_ID,
            accounts: &accounts,
            data: unsafe {
                core::slice::from_raw_parts(instruction_data.as_ptr() as *const u8, 18)
            },
        };

        invoke_signed(&deposit_ix, &account_infos, signer_seeds)?;

        Ok(())
    }

    fn deposit(ctx: &MarginfiDepositAccounts<'info>, amount: u64) -> ProgramResult {
        Self::deposit_signed(ctx, amount, &[])
    }
}
