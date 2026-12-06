use ckb_testtool::{
    builtin::ALWAYS_SUCCESS,
    context::Context,
    ckb_types::{
        bytes::Bytes,
    core::{
        EpochNumberWithFraction,
        HeaderBuilder,
        TransactionBuilder,
    },        packed::*,
        prelude::*,
    },
};

const MAX_CYCLES: u64 = 10_000_000;
const CAPACITY: u64 = 100_000_000_000; // 1000 CKB in shannons

#[test]
fn test_dao_deposit_accepts_zero_data() {
    let mut context = Context::default();

    // Load the actual DAO binary extracted from the devnet genesis cell.
    let dao_bin: Bytes = std::fs::read("../dao-genesis.bin")
        .expect("DAO binary missing")
        .into();

    let dao_out_point = context.deploy_cell(dao_bin);

    // Deploy an always-success lock.
    let success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());

    let success_lock = context
        .build_script(&success_out_point, Bytes::new())
        .expect("build success lock");

    // Build DAO Type Script with empty arguments.
    let dao_type = context
        .build_script(&dao_out_point, Bytes::new())
        .expect("build DAO type script");

    // Create a normal input cell (without DAO Type Script).
    let input_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(CAPACITY.pack())
            .lock(success_lock.clone())
            .build(),
        Bytes::new(),
    );

    // Attach block metadata to the input cell.
    let header = HeaderBuilder::default()
        .compact_target(0x20010000u32.pack())
        .build();

    context.insert_header(header.clone());
    context.link_cell_with_block(input_out_point.clone(), header.hash(), 0);

    let input = CellInput::new_builder()
        .previous_output(input_out_point)
        .build();

    // Create a new DAO deposit output with 8-byte zero data.
    let output = CellOutput::new_builder()
        .capacity(CAPACITY.pack())
        .lock(success_lock)
        .type_(Some(dao_type).pack())
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .output(output)
        .output_data(Bytes::from(vec![0; 8]).pack())
        .build();

    let tx = context.complete_tx(tx);

    let result = context.verify_tx(&tx, MAX_CYCLES);

    match result {
        Ok(cycles) => {
            println!("PASS: DAO deposit accepted; cycles: {}", cycles);
        }
        Err(error) => {
            panic!("DAO deposit verification failed: {:?}", error);
        }
    }
}

#[test]
fn test_dao_deposit_rejects_non_zero_data() {
    let mut context = Context::default();

    let dao_bin: Bytes = std::fs::read("../dao-genesis.bin")
        .expect("DAO binary missing")
        .into();

    let dao_out_point = context.deploy_cell(dao_bin);
    let success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());

    let success_lock = context
        .build_script(&success_out_point, Bytes::new())
        .expect("build success lock");

    let dao_type = context
        .build_script(&dao_out_point, Bytes::new())
        .expect("build DAO type script");

    let input_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(CAPACITY.pack())
            .lock(success_lock.clone())
            .build(),
        Bytes::new(),
    );

    let header = HeaderBuilder::default()
        .compact_target(0x20010000u32.pack())
        .build();

    context.insert_header(header.clone());
    context.link_cell_with_block(input_out_point.clone(), header.hash(), 0);

    let input = CellInput::new_builder()
        .previous_output(input_out_point)
        .build();

    let output = CellOutput::new_builder()
        .capacity(CAPACITY.pack())
        .lock(success_lock)
        .type_(Some(dao_type).pack())
        .build();

    // Invalid DAO deposit data: first byte is non-zero.
    let invalid_data = Bytes::from(vec![1, 0, 0, 0, 0, 0, 0, 0]);

    let tx = TransactionBuilder::default()
        .input(input)
        .output(output)
        .output_data(invalid_data.pack())
        .build();

    let tx = context.complete_tx(tx);
    let result = context.verify_tx(&tx, MAX_CYCLES);

    assert!(
        result.is_err(),
        "DAO script should reject non-zero deposit data"
    );

    let error_text = format!("{:?}", result.unwrap_err());

    assert!(
        error_text.contains("#-19"),
        "Expected ERROR_NEWLY_CREATED_CELL (-19), got: {}",
        error_text
    );

    println!("PASS: DAO script rejected non-zero deposit data");
    println!("Expected error: ERROR_NEWLY_CREATED_CELL (-19)");
}

#[test]
fn test_dao_prepare_accepts_valid_withdrawing_cell() {
    let mut context = Context::default();

    let dao_bin: Bytes = std::fs::read("../dao-genesis.bin")
        .expect("DAO binary missing")
        .into();

    let dao_out_point = context.deploy_cell(dao_bin);
    let success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());

    let success_lock = context
        .build_script(&success_out_point, Bytes::new())
        .expect("build success lock");

    let dao_type = context
        .build_script(&dao_out_point, Bytes::new())
        .expect("build DAO type script");

    // Simulate a DAO deposit cell.
    let deposit_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(CAPACITY.pack())
            .lock(success_lock.clone())
            .type_(Some(dao_type.clone()).pack())
            .build(),
        Bytes::from(vec![0; 8]),
    );

    // Associate the deposit cell with block number 1.
    let deposit_header = HeaderBuilder::default()
        .number(1u64.pack())
        .epoch(EpochNumberWithFraction::new(0, 0, 1800).pack())
        .compact_target(0x20010000u32.pack())
        .build();

    context.insert_header(deposit_header.clone());
    context.link_cell_with_block(
        deposit_out_point.clone(),
        deposit_header.hash(),
        0,
    );

    let input = CellInput::new_builder()
        .previous_output(deposit_out_point)
        .build();

    // Prepare output: same capacity and DAO Type Script.
    // Its data stores the original deposit block number (1).
    let withdrawing_output = CellOutput::new_builder()
        .capacity(CAPACITY.pack())
        .lock(success_lock)
        .type_(Some(dao_type).pack())
        .build();

    let withdrawing_data =
        Bytes::from(1u64.to_le_bytes().to_vec());

    let witness = WitnessArgs::new_builder()
        .input_type(
            Some(Bytes::from(0u64.to_le_bytes().to_vec())).pack()
        )
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .header_dep(deposit_header.hash())
        .output(withdrawing_output)
        .output_data(withdrawing_data.pack())
        .witness(witness.as_bytes().pack())
        .build();

    let tx = context.complete_tx(tx);
    let result = context.verify_tx(&tx, MAX_CYCLES);

    match result {
        Ok(cycles) => {
            println!(
                "PASS: DAO prepare accepted valid withdrawing cell; cycles: {}",
                cycles
            );
        }
        Err(error) => {
            panic!(
                "DAO prepare verification failed: {:?}",
                error
            );
        }
    }
}


#[test]
fn test_dao_prepare_rejects_wrong_deposit_block_number() {
    let mut context = Context::default();

    let dao_bin: Bytes = std::fs::read("../dao-genesis.bin")
        .expect("DAO binary missing")
        .into();

    let dao_out_point = context.deploy_cell(dao_bin);
    let success_out_point = context.deploy_cell(ALWAYS_SUCCESS.clone());

    let success_lock = context
        .build_script(&success_out_point, Bytes::new())
        .expect("build success lock");

    let dao_type = context
        .build_script(&dao_out_point, Bytes::new())
        .expect("build DAO type script");

    // Create DAO deposit cell with zero data.
    let deposit_out_point = context.create_cell(
        CellOutput::new_builder()
            .capacity(CAPACITY.pack())
            .lock(success_lock.clone())
            .type_(Some(dao_type.clone()).pack())
            .build(),
        Bytes::from(vec![0; 8]),
    );

    // Deposit header is block number 1.
    let deposit_header = HeaderBuilder::default()
        .number(1u64.pack())
        .epoch(EpochNumberWithFraction::new(0, 0, 1800).pack())
        .compact_target(0x20010000u32.pack())
        .build();

    context.insert_header(deposit_header.clone());
    context.link_cell_with_block(
        deposit_out_point.clone(),
        deposit_header.hash(),
        0,
    );

    let input = CellInput::new_builder()
        .previous_output(deposit_out_point)
        .build();

    let withdrawing_output = CellOutput::new_builder()
        .capacity(CAPACITY.pack())
        .lock(success_lock)
        .type_(Some(dao_type).pack())
        .build();

    // Intentionally wrong: deposit header is block 1, but output data says 2.
    let withdrawing_data = Bytes::from(2u64.to_le_bytes().to_vec());

    let witness = WitnessArgs::new_builder()
        .input_type(
            Some(Bytes::from(0u64.to_le_bytes().to_vec())).pack()
        )
        .build();

    let tx = TransactionBuilder::default()
        .input(input)
        .header_dep(deposit_header.hash())
        .output(withdrawing_output)
        .output_data(withdrawing_data.pack())
        .witness(witness.as_bytes().pack())
        .build();

    let tx = context.complete_tx(tx);
    let result = context.verify_tx(&tx, MAX_CYCLES);

    match result {
        Ok(_) => {
            panic!("DAO script unexpectedly accepted wrong deposit block number");
        }
        Err(error) => {
            let error_message = format!("{:?}", error);

            assert!(
                error_message.contains("#-20"),
                "Expected ERROR_INVALID_WITHDRAWING_CELL (-20), got: {}",
                error_message
            );

            println!("PASS: DAO prepare rejected wrong deposit block number");
            println!("Expected error: ERROR_INVALID_WITHDRAWING_CELL (-20)");
            println!("Actual error: {}", error_message);
        }
    }
}
