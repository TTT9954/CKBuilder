use ckb_hash::blake2b_256;
use std::{env, fs};

fn main() {
    let path = env::args().nth(1).expect("binary file path required");
    let data = fs::read(&path).expect("cannot read binary");

    let hash = blake2b_256(&data);
    let hash_hex: String = hash.iter().map(|b| format!("{:02x}", b)).collect();

    println!("File size : {} bytes", data.len());
    println!("CKB hash  : 0x{}", hash_hex);
}
