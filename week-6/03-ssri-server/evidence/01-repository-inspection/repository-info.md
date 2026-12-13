# SSRI Server — Repository Inspection

## Repository information

- Repository: ssri-server
- Base branch: master
- Experimental branch: experiment/legacy-set-content-2103
- Base commit: 3ee55286749aea831134a05283e8232b48b9bce4
- Base commit date: 2025-01-11
- Base commit message: fix: add cycle limit
- Working directory: E:\CKB\CKBuilder\week-6\03-ssri-server\ssri-server

## Related SDK

- Repository: ckb-ssri-std
- Commit: 93f3a77970d5b1864e7ca0ce13e61010061237f2
- Commit date: 2025-01-10
- Commit message: chore: rename ckb_ssri_sdk to ckb-ssri-std

## Project structure inspected

- src/main.rs — JSON-RPC server entry point and method registration.
- src/rpc_client.rs — CKB RPC and cell retrieval.
- src/ssri_vm.rs — CKB-VM execution and syscall handlers.
- src/types.rs — JSON-RPC and VM result data structures.
- src/error.rs — server error definitions.
- config.toml — active server configuration.

## JSON-RPC methods

- run_script_level_code
- run_script_level_script
- run_script_level_cell
- run_script_level_tx

## Runtime configuration

- CKB RPC: https://testnet.ckb.dev/
- Server address: 127.0.0.1:9090
- Script debug: false

An OffCKB configuration backup was also preserved separately.

## Scope

The server executes RISC-V scripts off-chain using CKB-VM and supplies
context retrieved through the configured CKB RPC endpoint.

This repository inspection does not establish consensus execution or
transaction commitment.
