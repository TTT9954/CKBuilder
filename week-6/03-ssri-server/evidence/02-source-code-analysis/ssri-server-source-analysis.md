# SSRI Server — Source Code Analysis

## 1. Server entry point

File: src/main.rs

The server registers four JSON-RPC execution methods:

- run_script_level_code
- run_script_level_script
- run_script_level_cell
- run_script_level_tx

The shared execution flow retrieves the requested transaction output
and cell data, prepares optional execution context, and invokes the
RISC-V VM execution function.

## 2. CKB RPC client

File: src/rpc_client.rs

The RPC client retrieves transaction information and cell output data.
It also provides cell-indexer functionality.

The executable is obtained from the selected cell's data.

## 3. VM execution

File: src/ssri_vm.rs

The server uses CKB-VM with an ISA configuration and a cycle limit.
It installs context-related syscall handlers, encodes script arguments,
loads the RISC-V binary, and executes it.

The execution result contains captured output content and cell dependency
information.

This is server-side off-chain execution, not CKB consensus validation.

## 4. Syscall handlers

The inspected implementation includes handlers for:

- 2041 — VM version
- 2052 — load script
- 2061 — load script hash
- 2071 — load cell
- 2081 — load cell by field
- 2092 — load cell data
- 2177 — debug
- 2277 — find out point by type
- 2287 — find cell by out point
- 2297 — find cell data by out point
- 2604 — pipe
- 2605 — write output content

The original base revision had syscall 2103 commented out.

## 5. Historical syscall investigation

Git history shows that syscall 2103 existed in an earlier implementation.
Commit 7cfcace introduced the 2605 handler and commented out the 2103
implementation.

The historical 2103 handler reads the output buffer address from A0
and reads the output length from memory addressed by A1.

For experimental compatibility testing, this historical handler was
restored on branch experiment/legacy-set-content-2103.

The 2604 and 2605 handlers were preserved.

## 6. Output capture

The VM context stores captured output in a shared optional byte buffer.
After execution, the server places the captured content in VmResult.

If no output is captured, the result contains empty content.

The experimental 2103 handler successfully captures output for the
tested SSRI.version and SSRI.get_methods requests.

## 7. SDK comparison

The related ckb-ssri-std SDK uses a procedural macro to generate
SSRI method dispatch and method-path identifiers.

The inspected macro defines built-in methods:

- SSRI.version
- SSRI.get_methods
- SSRI.has_methods

Its get_methods implementation uses a count-prefixed u64 vector
representation.

The Testnet get_methods runtime responses did not match the
count-prefixed response format expected by the inspected SDK macro.
The reason remains unresolved.

## 8. Technical conclusion

The experimental syscall restoration allows the tested Testnet script
to execute without the previous invalid syscall 2103 error.

SSRI.version returned 0x00 as expected.

SSRI.get_methods executed and returned output, but its pagination
and serialization compatibility with the inspected SDK remains
unverified.

No claim is made that complete SDK compatibility, consensus validation,
or transaction commitment has been achieved.
