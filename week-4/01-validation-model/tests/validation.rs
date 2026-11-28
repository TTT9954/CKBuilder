use ckb_testtool::{
    context::Context,
    ckb_types::{
        bytes::Bytes,
        core::{TransactionBuilder, TransactionView},
        packed::*,
        prelude::*,
    },
};
use std::path::PathBuf;

const MAX_CYCLES: u64 = 10_000_000;

fn build_transaction(args: &[u8]) -> (Context, TransactionView) {
    let mut context = Context::default();

    // Reuse the compiled Week 3 Rust Script.
    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes =
        std::fs::read(contract_path)
            .expect("Week 3 contract binary not found")
            .into();

    let out_point = context.deploy_cell(contract_bin);

    let lock_script = context
        .build_script(&out_point, Bytes::from(args.to_vec()))
        .expect("failed to build lock Script");

    // Input Cell protected by our custom Lock Script.
    let input_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(1000u64)
            .lock(lock_script.clone())
            .build(),
        Bytes::new(),
    );

    let input = CellInput::new_builder()
        .previous_output(input_out_point)
        .build();

    // Output Cell has the same Lock Script.
    let output = CellOutput::new_builder()
        .capacity(1000u64)
        .lock(lock_script)
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .output(output)
        .outputs_data(vec![Bytes::new()].pack())
        .build();

    let tx = context.complete_tx(tx);

    (context, tx)
}

#[test]
fn test_valid_lock_script() {
    let (context, tx) = build_transaction(b"hello");

    let result = context.verify_tx(&tx, MAX_CYCLES);

    assert!(result.is_ok(), "Valid Lock Script should pass");

    println!("PASS: Valid input Lock Script executed successfully");
}

#[test]
fn test_invalid_lock_script() {
    let (context, tx) = build_transaction(b"wrong");

    let result = context.verify_tx(&tx, MAX_CYCLES);

    assert!(result.is_err(), "Invalid Lock Script should be rejected");

    println!("PASS: Invalid input Lock Script was rejected");
}
#[test]
fn test_output_lock_script_not_executed() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    // Valid input Lock Script.
    let input_lock = context
        .build_script(&out_point, Bytes::from(b"hello".to_vec()))
        .expect("failed to build input lock");

    // Invalid output Lock Script.
    let output_lock = context
        .build_script(&out_point, Bytes::from(b"wrong".to_vec()))
        .expect("failed to build output lock");

    let input_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(1000u64)
            .lock(input_lock)
            .build(),
        Bytes::new(),
    );

    let input = CellInput::new_builder()
        .previous_output(input_out_point)
        .build();

    let output = CellOutput::new_builder()
        .capacity(1000u64)
        .lock(output_lock)
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .output(output)
        .outputs_data(vec![Bytes::new()].pack())
        .build();

    let tx = context.complete_tx(tx);

    let result = context.verify_tx(&tx, MAX_CYCLES);

    assert!(
        result.is_ok(),
        "Output Lock Script should not execute during creation"
    );

    println!("PASS: Output Lock Script was not executed during creation");
}
#[test]
fn test_input_type_script_validation() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    // Valid Lock Script.
    let lock_script = context
        .build_script(&out_point, Bytes::from(b"hello".to_vec()))
        .expect("failed to build lock");

    // Invalid Type Script.
    let type_script = context
        .build_script(&out_point, Bytes::from(b"wrong".to_vec()))
        .expect("failed to build type script");

    let input_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(1000u64)
            .lock(lock_script.clone())
            .type_(Some(type_script.clone()).pack())
            .build(),
        Bytes::new(),
    );

    let input = CellInput::new_builder()
        .previous_output(input_out_point)
        .build();

    let output = CellOutput::new_builder()
        .capacity(1000u64)
        .lock(lock_script)
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .output(output)
        .outputs_data(vec![Bytes::new()].pack())
        .build();

    let tx = context.complete_tx(tx);

    let result = context.verify_tx(&tx, MAX_CYCLES);

    assert!(
        result.is_err(),
        "Invalid input Type Script should be rejected"
    );

    println!("PASS: Invalid input Type Script was rejected");
}

#[test]
fn test_output_type_script_validation() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    // Valid input Lock Script.
    let lock_script = context
        .build_script(&out_point, Bytes::from(b"hello".to_vec()))
        .expect("failed to build lock");

    // Invalid output Type Script.
    let type_script = context
        .build_script(&out_point, Bytes::from(b"wrong".to_vec()))
        .expect("failed to build output type script");

    let input_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(1000u64)
            .lock(lock_script.clone())
            .build(),
        Bytes::new(),
    );

    let input = CellInput::new_builder()
        .previous_output(input_out_point)
        .build();

    let output = CellOutput::new_builder()
        .capacity(1000u64)
        .lock(lock_script)
        .type_(Some(type_script).pack())
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .output(output)
        .outputs_data(vec![Bytes::new()].pack())
        .build();

    let tx = context.complete_tx(tx);

    let result = context.verify_tx(&tx, MAX_CYCLES);

    assert!(
        result.is_err(),
        "Invalid output Type Script should be rejected"
    );

    println!("PASS: Invalid output Type Script was rejected");
}