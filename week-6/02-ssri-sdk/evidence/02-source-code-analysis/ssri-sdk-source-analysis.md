# SSRI SDK Source Code Analysis

Repository: ckb-ssri-std
Commit: 93f3a77

## 1. SDK Architecture
- Core crate: ckb-ssri-std
- Procedural macro crate: ckb-ssri-std-proc-macro
- Core library uses #![no_std].
- Main modules: public_module_traits, prelude, utils, macros.

## 2. SSRI Method Dispatch
- Procedural macro: ssri_methods.
- Method paths are generated using ckb_hash::blake2b_256.
- The first 8 hash bytes are converted to a u64 method path.
- Built-in methods include SSRI.version, SSRI.get_methods, SSRI.has_methods.
- Custom methods are mapped to generated match arms.

## 3. UDT Interface
- UDT trait defines transfer, verify_transfer, name, symbol,
  decimals, icon, mint and verify_mint.
- Amount parameters use u128.
- UDTPausable extends UDT.
- State-changing methods return Transaction objects.

## 4. Native Syscalls
- SYS_FIND_OUT_POINT_BY_TYPE = 2277.
- SYS_FIND_CELL_BY_OUT_POINT = 2287.
- SYS_FIND_CELL_DATA_BY_OUT_POINT = 2297.
- Native syscall wrappers use RISC-V ecall.
- High-level helpers load and validate returned data.

## 5. Fallback Logic
- should_fallback checks argv and VM version.
- Empty argv returns Ok(true).
- Non-empty argv with unexpected VM version returns InvalidVmVersion.
- Otherwise returns Ok(false).

## 6. Observed Repository Limitations
- native-simulator is referenced but not declared in Cargo features.
- simulator.rs was not present in the inspected source tree.
- No Rust unit or integration test files were found.
- Documentation examples contain inconsistencies with current source APIs.

Note: Findings describe the inspected repository revision.
Runtime behavior has not yet been independently validated.
