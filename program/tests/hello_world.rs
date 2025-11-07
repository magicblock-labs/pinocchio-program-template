use program_api::program::ID;
use solana_instruction::Instruction;
use {
    program_api::instruction,
    solana_instruction::AccountMeta,
    solana_program_test::{tokio, ProgramTest},
    solana_pubkey::Pubkey,
    solana_signer::Signer,
    solana_transaction::Transaction,
};

pub const PROGRAM: Pubkey = Pubkey::new_from_array(ID);

#[tokio::test]
async fn hello_world() {
    let context = ProgramTest::new("program", PROGRAM, None)
        .start_with_context()
        .await;

    let payer = context.payer.pubkey();

    // Build instruction
    let ix = Instruction {
        program_id: PROGRAM,
        accounts: vec![
            AccountMeta::new(payer, true),          // payer accuont
        ],
        data: vec![instruction::HELLO_WORLD],
    };

    let tx = Transaction::new_signed_with_payer(
        &[ix],
        Some(&context.payer.pubkey()),
        &[&context.payer],
        context.last_blockhash,
    );
    let res = context.banks_client.process_transaction(tx).await;
    assert!(res.is_ok());
}