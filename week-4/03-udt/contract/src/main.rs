
#![no_std]
#![no_main]


use alloc::vec::Vec;

use ckb_std::{
    ckb_constants::Source,
    ckb_types::prelude::*,
    default_alloc,
    entry,
    error::SysError,
    high_level::{
        load_cell_data, load_cell_lock_hash, load_script,
    },
};

entry!(program_entry);
default_alloc!();

const UDT_LEN: usize = 16;

#[derive(Debug)]
enum Error {
    InvalidArgs,
    InvalidAmount,
    AmountOverflow,
    Syscall(SysError),
}

impl From<SysError> for Error {
    fn from(err: SysError) -> Self {
        Error::Syscall(err)
    }
}

fn program_entry() -> i8 {
    match main() {
        Ok(()) => 0,
        Err(_) => 1,
    }
}

fn main() -> Result<(), Error> {
    // Load the currently executing Type Script.
    let script = load_script()?;
    let args: Vec<u8> = script.args().unpack();

    // The owner Lock Script Hash must be exactly 32 bytes.
    if args.len() != 32 {
        return Err(Error::InvalidArgs);
    }

    // Owner mode: allow minting or burning.
    if check_owner_mode(&args)? {
        return Ok(());
    }

    // Normal mode: token outputs cannot exceed token inputs.
    let inputs_amount = collect_amount(Source::GroupInput)?;
    let outputs_amount = collect_amount(Source::GroupOutput)?;

    if inputs_amount < outputs_amount {
        return Err(Error::InvalidAmount);
    }

    Ok(())
}

fn check_owner_mode(args: &[u8]) -> Result<bool, Error> {
    for i in 0.. {
        let lock_hash = match load_cell_lock_hash(i, Source::Input) {
            Ok(hash) => hash,
            Err(SysError::IndexOutOfBound) => return Ok(false),
            Err(err) => return Err(Error::Syscall(err)),
        };

        if args == lock_hash.as_slice() {
            return Ok(true);
        }
    }

    Ok(false)
}

fn collect_amount(source: Source) -> Result<u128, Error> {
    let mut total: u128 = 0;

    for i in 0.. {
        let data = match load_cell_data(i, source) {
            Ok(data) => data,
            Err(SysError::IndexOutOfBound) => break,
            Err(err) => return Err(Error::Syscall(err)),
        };

        if data.len() < UDT_LEN {
            return Err(Error::InvalidAmount);
        }

        let mut amount_bytes = [0u8; UDT_LEN];
        amount_bytes.copy_from_slice(&data[..UDT_LEN]);

        let amount = u128::from_le_bytes(amount_bytes);

        total = total
            .checked_add(amount)
            .ok_or(Error::AmountOverflow)?;
    }

    Ok(total)
}
