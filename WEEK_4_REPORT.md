# Nervos CKB Builder --- Week 4 Learning Report

**Repository:** https://github.com/TTT9954/CKBuilder\
**Workspace:** `E:\CKB\CKBuilder\week-4`\
**Reporting date:** 29 November 2026

## 1. Executive Summary

Week 4 covered five topics: the CKB validation model, script basics,
user-defined tokens (UDT), programming languages for CKB scripts, and
debugging.

The practical work included local tests, Rust/RISC-V builds, CKB-VM
execution, transaction fixtures, instruction traces, GDB remote
debugging, and flamegraph profiling.

**Overall results:** - Classes 1--3: 12 tests passed. - Class 4:
JavaScript example successfully executed through the QuickJS-based
`ckb-js-vm` runtime inside CKB-VM. - Class 5: Successful and failed
transaction execution, instruction stepping, instruction decoding, GDB
session capture, and flamegraph profiling completed. - Limitations:
coverage output remained empty; the transaction dumper could not resolve
the fixture's previous output on the local devnet; GDB breakpoints were
not supported by the active remote stub.

## 2. Environment and Tools

  -----------------------------------------------------------------------
  Item                                Environment
  ----------------------------------- -----------------------------------
  Repository                          `TTT9954/CKBuilder`

  Week 4 workspace                    `E:\CKB\CKBuilder\week-4`

  Operating environment               Windows PowerShell; WSL Ubuntu used
                                      for Class 4 RISC-V build and GDB

  CKB debugger                        `ckb-debugger 1.1.1`

  CKB test framework                  `ckb-testtool 1.1.1` (Class 3)

  Rust toolchain                      `rustc` / `cargo 1.100.0`

  Rust target                         `riscv64imac-unknown-none-elf`

  JavaScript tooling                  Node.js `v24.22.1`; pnpm `10.4.1`

  GDB                                 `gdb-multiarch 17.1` in WSL
  -----------------------------------------------------------------------

## 3. Class-by-Class Results

### 3.1 Validation Model

**Workspace:** `week-4\01-validation-model`

Studied CKB transaction validation and tested how lock scripts and type
scripts are executed for transaction inputs and outputs.

Tests passed: - `test_valid_lock_script` - `test_invalid_lock_script` -
`test_output_lock_script_not_executed` -
`test_input_type_script_validation` -
`test_output_type_script_validation`

**Result:** 5 tests passed. Screenshots were preserved in the class
workspace.

### 3.2 Script Basics

**Workspace:** `week-4\02-script-basics`

Explored script structure and identity, hash types, deterministic script
hashing, hash sensitivity, and Molecule serialization.

Tests passed: - `test_script_structure_and_identity` -
`test_script_hash_types` - `test_script_hash_determinism` -
`test_script_hash_sensitivity` - `test_script_molecule_serialization`

**Key concepts:** - A script is identified by `code_hash`, `hash_type`,
and `args`. - Hash types examined: `data` (`0x00`), `type` (`0x01`), and
`data1` (`0x02`). - The tested Molecule serialization was 58 bytes.

**Result:** 5 tests passed.

### 3.3 User-Defined Token (UDT)

**Workspace:** `week-4\03-udt`

Built a simplified Rust UDT validation contract for the RISC-V target
and tested transfer validation using `ckb-testtool`.

Test results: - **Valid transfer:** input amount `1,000` → output amount
`1,000`; accepted (19,813 cycles). - **Unauthorized token creation:**
input amount `1,000` → output amount `1,001`; rejected with
`ValidationFailure`.

**Key concepts:** - Token amounts were represented as 16-byte
little-endian `u128` data. - The owner argument used a 32-byte value. -
The implementation was a learning exercise, not a production-ready token
contract. Its owner-mode behavior was simplified; non-owner validation
rejected inflation but permitted burning.

**Result:** 2 tests passed.

### 3.4 Program Languages for Script

**Workspace:** `week-4\04-program-languages-for-script\ckb-js-vm`

Completed a practical JavaScript execution exercise using the Nervos
`ckb-js-vm` project.

Work completed: - Cloned `https://github.com/nervosnetwork/ckb-js-vm`. -
Initialized its submodules. - Built the RISC-V `ckb-js-vm` runtime in
WSL and copied the resulting ELF binary into the Windows workspace. -
Installed JavaScript dependencies and built the workspace packages and
examples with pnpm. - Executed JavaScript bytecode through
`ckb-debugger` using the RISC-V `ckb-js-vm` binary.

**Execution result:** `Run result: 0`; recorded example execution used
15,973,270 cycles.

**Important technical distinction:** This exercise ran JavaScript
through a QuickJS-based runtime inside CKB-VM. It was **not** a
demonstration of an ordinary WebAssembly module being executed directly
by CKB-VM. The JavaScript `.bc` input should not be described as a WASM
module.

### 3.5 Debugging

**Workspace:** `week-4\05-debugging`

Used copies of the Week 3 script binary and transaction fixtures in the
Week 4 workspace. The original Week 3 files were left unchanged.

#### Transaction execution

The successful fixture completed with `Run result: 0`: - VM pre-gather:
8,160 cycles. - Syscall collection: 8,160 cycles. - Actual execution:
3,625 cycles.

A separate failure fixture changed the lock-script args from the
expected value `hello` to `wrong`. The local mock transaction returned
`Run result: 1` with 3,625 actual cycles.

This was a local debugger test, not an on-chain transaction submission.

#### Instruction-level debugging and GDB

Generated a 12,258-line RISC-V step log.

Connected WSL `gdb-multiarch` to the Windows `ckb-debugger` GDB remote
endpoint after setting the architecture to `riscv:rv64` and loading the
ELF executable. Inspected the entry point, disassembly, registers, and
program counter.

Single-stepping confirmed these PC transitions:

  Program counter   Observation
  ----------------- ----------------------------------------
  `0x12020`         Entry point; `lw a0,0(sp)`
  `0x12022`         After first step
  `0x12024`         After second step
  `0x12026`         After third step; `auipc ra,0` is next

**GDB limitations:** - The inferior exited before the AUIPC result could
be inspected. - Software breakpoints did not stop execution. - Hardware
breakpoint insertion failed in the remote stub. - The binary had no
debugging symbols, so debugging was at assembly level rather than Rust
source level.

The GDB session log was saved.

#### Instruction decoding

Used `ckb-debugger` decode-instruction mode:

  Machine code   Decoded instruction
  -------------- ----------------------------
  `0x00000097`   `auipc ra,0`
  `0x0F0080E7`   `jalr_version1 ra,240(ra)`

Results were saved in `class5-instruction-decode-results.txt`.

#### Flamegraph profiling

Flamegraph profiling completed and generated `class5-flamegraph.txt`
(3,431 bytes).

The output uses folded-stack format and address-based function labels
such as `func_0x12020`. Unknown symbol labels are expected because the
binary has no debugging symbols.

#### Coverage

Coverage was attempted with `--enable-coverage` and `--coverage-output`.
The debugger executed the transaction successfully, but
`class5-coverage.info` remained **0 bytes**. No usable coverage records
were generated; therefore, no coverage percentage can be claimed.

#### Transaction dumper

The `ckb-transaction-dumper` CLI was investigated and the raw
transaction was extracted from the fixture. The dumper parsed the
transaction but could not resolve its previous output because the
referenced transaction was not present on the local devnet.

This exercise is recorded as blocked by the fixture/devnet data, not as
successfully completed.

## 4. Evidence and Deliverables

  ------------------------------------------------------------------------
  Class                               Evidence
  ----------------------------------- ------------------------------------
  Class 1                             Five passing test cases and
                                      screenshots in
                                      `01-validation-model`.

  Class 2                             Five passing test cases and
                                      screenshots in `02-script-basics`.

  Class 3                             Two passing UDT tests, RISC-V
                                      contract, and test sources in
                                      `03-udt`.

  Class 4                             `ckb-js-vm` runtime binary, built
                                      workspace/examples, and execution
                                      evidence in
                                      `04-program-languages-for-script`.
                                      
  Class 5                             Transaction fixtures, copied script
                                      binary, step log, GDB session log,
                                      instruction-decoding results,
                                      flamegraph output, failed-execution
                                      log, and screenshots in
                                      `05-debugging`.
  ------------------------------------------------------------------------

## 5. Overall Outcome

The five Week 4 learning topics were covered.

-   Classes 1--3 produced **12 passing tests**.
-   Class 4's JavaScript-in-CKB-VM practical execution succeeded.
-   Class 5 produced transaction execution logs, an instruction step
    log, GDB session evidence, instruction-decoding results, and
    flamegraph data.
-   The coverage and transaction-dumper limitations are documented
    explicitly.

The work strengthened practical understanding of CKB script validation,
script identity, transaction execution, UDT validation logic, RISC-V
execution, debugging workflows, and performance profiling.
