use ckb_testtool::{
    context::Context,
    ckb_types::{
        bytes::Bytes,
        prelude::{Builder, Entity},
    },
};
use std::path::PathBuf;

#[test]
fn test_script_structure_and_identity() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    // First Script: args = "hello"
    let script_hello = context
        .build_script(&out_point, Bytes::from(b"hello".to_vec()))
        .expect("failed to build hello Script");

    println!("=== Script A ===");
    println!("code_hash: {:?}", script_hello.code_hash());
    println!("hash_type: {:?}", script_hello.hash_type());
    println!("args: {:?}", script_hello.args());
    println!("script_hash: {:?}", script_hello.calc_script_hash());

    // Second Script: same code, different args.
    let script_world = context
        .build_script(&out_point, Bytes::from(b"world".to_vec()))
        .expect("failed to build world Script");

    println!("=== Script B ===");
    println!("code_hash: {:?}", script_world.code_hash());
    println!("hash_type: {:?}", script_world.hash_type());
    println!("args: {:?}", script_world.args());
    println!("script_hash: {:?}", script_world.calc_script_hash());

    // Same executable and hash type.
    assert_eq!(script_hello.code_hash(), script_world.code_hash());
    assert_eq!(script_hello.hash_type(), script_world.hash_type());

    // Different arguments produce different Script hashes.
    assert_ne!(
        script_hello.calc_script_hash(),
        script_world.calc_script_hash()
    );

    println!("PASS: Script identity changes when args change");
}
#[test]
fn test_script_hash_types() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    let args = Bytes::from(b"hello".to_vec());

    let data_script = context
        .build_script(&out_point, args.clone())
        .expect("failed to build data Script")
        .as_builder()
        .hash_type(0u8)
        .build();

    let type_script = data_script
        .clone()
        .as_builder()
        .hash_type(1u8)
        .build();

    let data1_script = data_script
        .clone()
        .as_builder()
        .hash_type(2u8)
        .build();

    println!("data hash_type: {:?}", data_script.hash_type());
    println!("type hash_type: {:?}", type_script.hash_type());
    println!("data1 hash_type: {:?}", data1_script.hash_type());

    println!("data script hash: {:?}", data_script.calc_script_hash());
    println!("type script hash: {:?}", type_script.calc_script_hash());
    println!("data1 script hash: {:?}", data1_script.calc_script_hash());

    assert_ne!(
        data_script.calc_script_hash(),
        type_script.calc_script_hash()
    );

    assert_ne!(
        type_script.calc_script_hash(),
        data1_script.calc_script_hash()
    );

    assert_ne!(
        data_script.calc_script_hash(),
        data1_script.calc_script_hash()
    );

    println!("PASS: Different hash_type values produce different Script hashes");
}
#[test]
fn test_script_hash_determinism() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    let args = Bytes::from(b"hello".to_vec());

    let script_a = context
        .build_script(&out_point, args.clone())
        .expect("failed to build Script A");

    let script_b = context
        .build_script(&out_point, args)
        .expect("failed to build Script B");

    let hash_a = script_a.calc_script_hash();
    let hash_b = script_b.calc_script_hash();

    println!("Script A hash: {:?}", hash_a);
    println!("Script B hash: {:?}", hash_b);

    assert_eq!(hash_a, hash_b);

    println!("PASS: Identical Script fields produce identical Script hashes");
}
#[test]
fn test_script_molecule_serialization() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    let script = context
        .build_script(&out_point, Bytes::from(b"hello".to_vec()))
        .expect("failed to build Script");

    let serialized = script.as_bytes();

    println!("Serialized Script: {:?}", serialized);
    println!("Serialized length: {} bytes", serialized.len());
    println!("Code hash: {:?}", script.code_hash());
    println!("Hash type: {:?}", script.hash_type());
    println!("Args: {:?}", script.args());

    assert!(!serialized.is_empty());

    println!("PASS: Script serialized successfully using Molecule");
}

#[test]
fn test_script_hash_sensitivity() {
    let mut context = Context::default();

    let contract_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../week-3/02-first-ckb-script/ckb-hello-script/contract/target/riscv64imac-unknown-none-elf/release/ckb-hello-script");

    let contract_bin: Bytes = std::fs::read(contract_path)
        .expect("Week 3 contract binary not found")
        .into();

    let out_point = context.deploy_cell(contract_bin);

    let original = context
        .build_script(&out_point, Bytes::from(b"hello".to_vec()))
        .expect("failed to build original Script");

    // Change only args
    let changed_args = original
        .clone()
        .as_builder()
        .args(Bytes::from(b"world".to_vec()))
        .build();

    // Change only hash_type
    let changed_hash_type = original
        .clone()
        .as_builder()
        .hash_type(0u8)
        .build();

    let original_hash = original.calc_script_hash();
    let args_hash = changed_args.calc_script_hash();
    let hash_type_hash = changed_hash_type.calc_script_hash();

    println!("Original Script hash: {:?}", original_hash);
    println!("Changed args hash: {:?}", args_hash);
    println!("Changed hash_type hash: {:?}", hash_type_hash);

    assert_ne!(original_hash, args_hash);
    assert_ne!(original_hash, hash_type_hash);

    println!("PASS: Changing args or hash_type changes Script identity");
}
