# SSRI Server Runtime Validation

Date: 2026-12-13
Repository branch: experiment/legacy-set-content-2103
Base commit: 3ee55286749aea831134a05283e8232b48b9bce4

## 1. Legacy syscall compatibility

The original Testnet example initially failed with:
JSON-RPC error 1004: Failed to run program: invalid syscall 2103.

The historical 2103 set_content handler was restored experimentally
in src/ssri_vm.rs. The existing 2604 and 2605 handlers were preserved.

## 2. Runtime tests

### SSRI.version
Result: PASS
Returned content: 0x00

### SSRI.get_methods
Result: EXECUTION COMPLETED; RESPONSE FORMAT UNDER INVESTIGATION.

Observed responses:
- Offset 0, limit 10: 64 bytes.
- Offset 0, limit 1: 40 bytes.
- Offset 1, limit 1: 56 bytes.

The offset changes the returned content, and the server logs confirm
the intended arguments reached the VM.

These responses do not match the count-prefixed serialization expected
by the inspected ckb-ssri-std macro. The exact cause remains unresolved.

## 3. Build validation

Command: cargo check --all-targets
Result: PASS
Exit code: 0

Command: git diff --check
Result: PASS
Exit code: 0
Note: Git displayed a non-fatal LF/CRLF warning for config.toml.

## 4. Scope and limitations

This experiment validates off-chain SSRI server execution and output
capture for the tested methods. It does not establish complete SSRI
SDK compatibility, consensus validation, or transaction commitment.

The experimental source change has not been committed.
