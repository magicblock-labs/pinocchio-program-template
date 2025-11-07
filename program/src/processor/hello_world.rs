use pinocchio::msg;
use pinocchio::{account_info::AccountInfo, ProgramResult};

#[inline(always)]
pub fn process_hello_world(
    _accounts: &[AccountInfo],
    _instruction_data: &[u8],
) -> ProgramResult {

    msg!("+ Processing HelloWorld");

    Ok(())
}