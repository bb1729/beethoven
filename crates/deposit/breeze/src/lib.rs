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

pub const BREEZE_PROGRAM_ID: Address =
    Address::from_str_const("brzp8fNvHCBRi8UcCnTQUgQ2bQ4JnJTJtCvPzpKf2ty");
const DEPOSIT_DISCRIMINATOR: u8 = 8;

pub struct Breeze;

pub struct BreezeDepositAccounts<'info> {
    pub breeze_program: &'info AccountView,
    pub global_config: &'info AccountView,
    pub fund: &'info AccountView,
    pub fund_base_asset_token_account: &'info AccountView,
    pub user_fund: &'info AccountView,
    pub user: &'info AccountView,
    pub user_token_account: &'info AccountView,
    pub token_program: &'info AccountView,
    pub system_program: &'info AccountView,
    pub marginfi_bank: &'info AccountView,
    pub marginfi_account: &'info AccountView,
    pub marginfi_group: &'info AccountView,
    pub drift_account: &'info AccountView,
    pub drift_spot_market: &'info AccountView,
    pub drift_state: &'info AccountView,
    pub drift_oracle: &'info AccountView,
    pub drift_spot_market_vault: &'info AccountView,
    pub marginfi_program: &'info AccountView,
    pub drift_program: &'info AccountView,
    pub klend_program: &'info AccountView,
    pub kamino_reserve: &'info AccountView,
    pub kamino_lending_market: &'info AccountView,
    pub kamino_scope_prices: &'info AccountView,
    pub kamino_obligation: &'info AccountView,
    pub jup_lending: &'info AccountView,
    pub jup_f_token_account: &'info AccountView,
    pub base_asset_mint: &'info AccountView,
}

impl<'info> TryFrom<&'info [AccountView]> for BreezeDepositAccounts<'info> {
    type Error = ProgramError;

    fn try_from(accounts: &'info [AccountView]) -> Result<Self, Self::Error> {
        if accounts.len() < 27 {
            return Err(ProgramError::NotEnoughAccountKeys);
        }

        let [breeze_program, global_config, fund, fund_base_asset_token_account, user_fund, user, user_token_account, token_program, system_program, marginfi_bank, marginfi_account, marginfi_group, drift_account, drift_spot_market, drift_state, drift_oracle, drift_spot_market_vault, marginfi_program, drift_program, klend_program, kamino_reserve, kamino_lending_market, kamino_scope_prices, kamino_obligation, jup_lending, jup_f_token_account, base_asset_mint, ..] =
            accounts
        else {
            return Err(ProgramError::NotEnoughAccountKeys);
        };

        Ok(BreezeDepositAccounts {
            breeze_program,
            global_config,
            fund,
            fund_base_asset_token_account,
            user_fund,
            user,
            user_token_account,
            token_program,
            system_program,
            marginfi_bank,
            marginfi_account,
            marginfi_group,
            drift_account,
            drift_spot_market,
            drift_state,
            drift_oracle,
            drift_spot_market_vault,
            marginfi_program,
            drift_program,
            klend_program,
            kamino_reserve,
            kamino_lending_market,
            kamino_scope_prices,
            kamino_obligation,
            jup_lending,
            jup_f_token_account,
            base_asset_mint,
        })
    }
}

impl<'info> Deposit<'info> for Breeze {
    type Accounts = BreezeDepositAccounts<'info>;

    fn deposit_signed(
        ctx: &BreezeDepositAccounts<'info>,
        amount: u64,
        signer_seeds: &[Signer],
    ) -> ProgramResult {
        let accounts = [
            InstructionAccount::readonly(ctx.global_config.address()),
            InstructionAccount::writable(ctx.fund.address()),
            InstructionAccount::writable(ctx.fund_base_asset_token_account.address()),
            InstructionAccount::writable(ctx.user_fund.address()),
            InstructionAccount::writable_signer(ctx.user.address()),
            InstructionAccount::writable(ctx.user_token_account.address()),
            InstructionAccount::readonly(ctx.token_program.address()),
            InstructionAccount::readonly(ctx.system_program.address()),
            InstructionAccount::writable(ctx.marginfi_bank.address()),
            InstructionAccount::readonly(ctx.marginfi_account.address()),
            InstructionAccount::readonly(ctx.marginfi_group.address()),
            InstructionAccount::readonly(ctx.drift_account.address()),
            InstructionAccount::writable(ctx.drift_spot_market.address()),
            InstructionAccount::readonly(ctx.drift_state.address()),
            InstructionAccount::readonly(ctx.drift_oracle.address()),
            InstructionAccount::readonly(ctx.drift_spot_market_vault.address()),
            InstructionAccount::readonly(ctx.marginfi_program.address()),
            InstructionAccount::readonly(ctx.drift_program.address()),
            InstructionAccount::readonly(ctx.klend_program.address()),
            InstructionAccount::writable(ctx.kamino_reserve.address()),
            InstructionAccount::readonly(ctx.kamino_lending_market.address()),
            InstructionAccount::writable(ctx.kamino_scope_prices.address()),
            InstructionAccount::writable(ctx.kamino_obligation.address()),
            InstructionAccount::readonly(ctx.jup_lending.address()),
            InstructionAccount::writable(ctx.jup_f_token_account.address()),
            InstructionAccount::readonly(ctx.base_asset_mint.address()),
        ];

        let account_infos = [
            ctx.global_config,
            ctx.fund,
            ctx.fund_base_asset_token_account,
            ctx.user_fund,
            ctx.user,
            ctx.user_token_account,
            ctx.token_program,
            ctx.system_program,
            ctx.marginfi_bank,
            ctx.marginfi_account,
            ctx.marginfi_group,
            ctx.drift_account,
            ctx.drift_spot_market,
            ctx.drift_state,
            ctx.drift_oracle,
            ctx.drift_spot_market_vault,
            ctx.marginfi_program,
            ctx.drift_program,
            ctx.klend_program,
            ctx.kamino_reserve,
            ctx.kamino_lending_market,
            ctx.kamino_scope_prices,
            ctx.kamino_obligation,
            ctx.jup_lending,
            ctx.jup_f_token_account,
            ctx.base_asset_mint,
        ];

        let mut instruction_data = MaybeUninit::<[u8; 9]>::uninit();
        unsafe {
            let ptr = instruction_data.as_mut_ptr() as *mut u8;
            core::ptr::write(ptr, DEPOSIT_DISCRIMINATOR);
            core::ptr::copy_nonoverlapping(amount.to_le_bytes().as_ptr(), ptr.add(1), 8);
        }

        let deposit_ix = InstructionView {
            program_id: &BREEZE_PROGRAM_ID,
            accounts: &accounts,
            data: unsafe { core::slice::from_raw_parts(instruction_data.as_ptr() as *const u8, 9) },
        };

        invoke_signed(&deposit_ix, &account_infos, signer_seeds)?;

        Ok(())
    }

    fn deposit(ctx: &BreezeDepositAccounts<'info>, amount: u64) -> ProgramResult {
        Self::deposit_signed(ctx, amount, &[])
    }
}
