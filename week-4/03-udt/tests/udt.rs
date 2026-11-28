
use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    context::Context,
    ckb_types::{
        bytes::Bytes,
        core::{ScriptHashType, TransactionBuilder},
        packed::*,
        prelude::*,
    },
};
use std::path::PathBuf;

const MAX_CYCLES: u64 = 10_000_000;
const UDT_DATA_SIZE: usize = 16;

fn deploy_udt(context: &mut Context) -> OutPoint {
    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("contract/target/riscv64imac-unknown-none-elf/release/ckb-sudt");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("UDT contract binary not found. Build the contract first.")
        .into();

    println!("Contract binary size: {} bytes", contract_bin.len());

    context.deploy_cell(contract_bin)
}

fn build_lock_script(context: &mut Context) -> Script {
    let lock_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());

    context
        .build_script_with_hash_type(
            &lock_out_point,
            ScriptHashType::Data,
            Bytes::new(),
        )
        .expect("failed to build ALWAYS_SUCCESS Lock Script")
}

fn build_udt_script(
    context: &mut Context,
    code_out_point: &OutPoint,
    lock_script: &Script,
) -> Script {
    let mut owner_args = lock_script.calc_script_hash().as_slice().to_vec();
    owner_args[0] ^= 0x01;

    println!("UDT owner argument size: {} bytes", owner_args.len());

    context
        .build_script(code_out_point, Bytes::from(owner_args))
        .expect("failed to build UDT Type Script")
}

fn encode_amount(amount: u128) -> Bytes {
    Bytes::from(amount.to_le_bytes().to_vec())
}

fn build_transfer_tx(
    context: &mut Context,
    udt_script: Script,
    lock_script: Script,
    input_amount: u128,
    output_amount: u128,
) -> ckb_testtool::ckb_types::core::TransactionView {
    let input_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(1000u64)
            .lock(lock_script.clone())
            .type_(Some(udt_script.clone()).pack())
            .build(),
        encode_amount(input_amount),
    );

    let input = CellInput::new_builder()
        .previous_output(input_out_point)
        .build();

    let output = CellOutput::new_builder()
        .capacity(1000u64)
        .lock(lock_script)
        .type_(Some(udt_script).pack())
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .output(output)
        .outputs_data(vec![encode_amount(output_amount)].pack())
        .build();

    context.complete_tx(tx)
}

#[test]
fn test_udt_valid_transfer_executes_in_ckb_vm() {
    let input_amount: u128 = 1000;
    let output_amount: u128 = 1000;

    println!("\n========== UDT VALID TRANSFER ==========");
    println!("Input token amount : {}", input_amount);
    println!("Output token amount: {}", output_amount);
    println!("Token data size    : {} bytes", UDT_DATA_SIZE);
    println!("Expected behavior  : ACCEPT");

    let mut context = Context::default();

    let lock_script = build_lock_script(&mut context);
    let code_out_point = deploy_udt(&mut context);
    let udt_script =
        build_udt_script(&mut context, &code_out_point, &lock_script);

    let tx = build_transfer_tx(
        &mut context,
        udt_script,
        lock_script,
        input_amount,
        output_amount,
    );

    println!("Transaction built  : YES");
    println!("Verification       : Running CKB VM...");

    match context.verify_tx(&tx, MAX_CYCLES) {
        Ok(cycles) => {
            println!("CKB VM result      : SUCCESS");
            println!("Execution cycles   : {}", cycles);
            println!("Result             : PASS");
        }
        Err(err) => {
            panic!("Valid UDT transfer unexpectedly failed: {:?}", err);
        }
    }

    println!("========================================");
}

#[test]
fn test_udt_rejects_token_creation() {
    let input_amount: u128 = 1000;
    let output_amount: u128 = 1001;

    println!("\n====== UNAUTHORIZED TOKEN CREATION ======");
    println!("Input token amount : {}", input_amount);
    println!("Output token amount: {}", output_amount);
    println!("Excess tokens      : {}", output_amount - input_amount);
    println!("Token data size    : {} bytes", UDT_DATA_SIZE);
    println!("Expected behavior  : REJECT");

    let mut context = Context::default();

    let lock_script = build_lock_script(&mut context);
    let code_out_point = deploy_udt(&mut context);
    let udt_script =
        build_udt_script(&mut context, &code_out_point, &lock_script);

    let tx = build_transfer_tx(
        &mut context,
        udt_script,
        lock_script,
        input_amount,
        output_amount,
    );

    println!("Transaction built  : YES");
    println!("Verification       : Running CKB VM...");

    match context.verify_tx(&tx, MAX_CYCLES) {
        Ok(cycles) => {
            panic!(
                "UDT contract unexpectedly accepted token creation! Cycles: {}",
                cycles
            );
        }
        Err(err) => {
            println!("CKB VM result      : REJECTED");
            println!("Verification error : {:?}", err);
            println!("Result             : PASS");
        }
    }

    println!("=========================================");
}
