# WEEK 6 REPORT --- SSRI & Pausable UDT

## 1. Overview

**Workspace:** `E:\CKB\CKBuilder\week-6\`\
**Network:** OffCKB local devnet\
**CKB RPC:** `http://127.0.0.1:8114`\
**SSRI Server:** `http://127.0.0.1:9090`

Week 6 focused on understanding the Script-Sourced Rich Information
(SSRI) protocol, reviewing and validating the SSRI SDK and server, and
deploying and exercising a Pausable UDT contract.

This report covers the work completed in Parts 1--4.

## 2. Part 1 --- SSRI Architecture

Created architecture and fundamentals documentation:

-   `01-ssri-architecture/ssri-overview.md`
-   `01-ssri-architecture/ssri-fundamentals.md`

Topics covered:

-   SSRI purpose and its relationship to CKB scripts.
-   Method discovery and method-path derivation.
-   SSRI method invocation and off-chain execution.
-   Serialization and syscall concepts.
-   UDT and Pausable UDT use cases.
-   Security and validation considerations.

## 3. Part 2 --- SSRI SDK

**Repository:** `02-ssri-sdk/ckb-ssri-std`\
**Reviewed commit:** `93f3a77970d5b1864e7ca0ce13e61010061237f2`

Work completed:

-   Inspected SDK crate structure, traits, proc macros and
    syscall-related code.
-   Reviewed built-in methods: `SSRI.version`, `SSRI.get_methods`, and
    `SSRI.has_methods`.
-   Reviewed UDT methods and `UDTPausable` interfaces.
-   Examined method-path derivation using the first eight bytes of
    `blake2b_256`, interpreted as little-endian `u64`.
-   Identified serialization and documentation-example caveats.

Validation:

-   `cargo check --workspace`: **PASS** (with warnings).
-   `cargo test --workspace`: **FAIL overall**. Doctest failures were
    associated with stale or incomplete documentation examples,
    including missing imports and outdated trait examples. This result
    is not represented as a successful test-suite run.

Evidence is stored under:

-   `02-ssri-sdk/evidence/01-repository-inspection/`
-   `02-ssri-sdk/evidence/02-source-code-analysis/`
-   `02-ssri-sdk/evidence/03-build-validation/`
-   `02-ssri-sdk/evidence/04-test-validation/`

## 4. Part 3 --- SSRI Server

**Repository:** `03-ssri-server/ssri-server`

Work completed:

-   Inspected the SSRI server JSON-RPC interface and script execution
    flow.
-   Reviewed supported script execution methods and syscall handling.
-   Configured the server to connect to the local OffCKB RPC endpoint.
-   Ran the server locally at `http://127.0.0.1:9090`.
-   Restored the historical syscall `2103` handler on the experiment
    branch for compatibility investigation.

Validation:

-   `cargo check --all-targets`: **PASS**.
-   `git diff --check`: **PASS**, with a line-ending warning.
-   Exercised SSRI calls against the server and recorded runtime
    responses.

The server performs off-chain script execution. It does not
independently sign, submit, or commit transactions. The Part 3 server
was reused as the execution infrastructure for Part 4.

The experimental changes and configuration backups remain in the Part 3
repository; they should not be represented as an upstream merge or
production release.

## 5. Part 4 --- Pausable UDT

**Workspace:** `04-pausable-udt`\
**Reference repository:** `Alive24/pausable-udt`\
**Reviewed commit:** `38f11ef0529e65dc7c5ecf37541a57ca923e9852`

### 5.1 Architecture and source review

Reviewed:

-   SSRI method registration and dispatch.
-   UDT metadata and token methods.
-   Pause and unpause implementation.
-   In-contract and external pause-list data structures.
-   Fallback transaction validation.
-   Owner-mode mint validation and permission-related code paths.
-   README transaction recipes and proxy-lock / multisig design.

The contract exposes 13 registered method paths, including the three
SSRI built-ins:

-   `SSRI.version`
-   `SSRI.get_methods`
-   `SSRI.has_methods`

The remaining registered methods cover UDT metadata, transfer/mint, and
Pausable UDT pause-list operations.

### 5.2 Build and deployment

A RISC-V release artifact was produced using the experimental
target-feature configuration required by the local toolchain. The
initial Makefile build encountered an LLVM atomic-instruction issue; a
controlled Cargo build succeeded, while the Makefile post-build copy
step had a separate target-path issue.

Deployment to OffCKB devnet was successful.

**Deployment transaction:**

`0xa5e26e085440f77e39731715733e31195283678c76da90ffe2199a8b0c13a408`

-   Transaction status: `committed`
-   Block number: `0x6720` (26,400)
-   Output index: `0`
-   Deployed cell status: `live`
-   Deployment configuration and `scripts.json` were generated.

The deployed cell was queried through CKB RPC and confirmed live. The
deployment result is distinct from the migration JSON `type_id` field;
runtime calls used the deployed cell's actual outpoint.

### 5.3 SSRI runtime validation

The Part 3 SSRI server was configured to use OffCKB and was used to
invoke the deployed Pausable UDT script.

  --------------------------------------------------------------------------------
  Method                           Observed result         Status
  -------------------------------- ----------------------- -----------------------
  `SSRI.version`                   `0x00`                  PASS

  `SSRI.get_methods`               13 method paths across  PASS
                                   two pages               

  `UDT.name`                       `Pausable UDT`          PASS

  `UDT.symbol`                     `PUDT`                  PASS

  `UDT.decimals`                   `6`                     PASS

  `UDTPausable.is_paused`          `false` for the test    PASS
                                   lock hash               

  `UDTPausable.enumerate_paused`   RPC error `1003`:       BLOCKED
                                   `Script returns -1`     
  --------------------------------------------------------------------------------

The metadata methods and basic pause-status query executed successfully.
`enumerate_paused` did not return a valid list and is not marked as
passed.

### 5.4 Pause / Unpause status

The reference README describes Pause/Unpause as available when an
external pausable-data cell is used. Its transaction design includes a
proxy-lock cell protected by multisig.

The current deployed configuration does not define the external
pause-data Type Script. Consequently:

-   No Pause transaction is claimed as executed or committed.
-   No Unpause transaction is claimed as executed or committed.
-   The SSRI method invocation capability is distinct from transaction
    authorization and submission.
-   Enabling this workflow requires configuring the external pause-data
    cell and proxy-lock arrangement, then building and deploying a
    correspondingly configured contract.

### 5.5 Part 4 documentation

Created or prepared documentation under:

-   `04-pausable-udt/interfaces/`
-   `04-pausable-udt/pause-unpause/`
-   `04-pausable-udt/transaction-workflow/`
-   `04-pausable-udt/deployment/`

The Part 4 report records the deployment, runtime outcomes, workflow
design, and remaining limitations without overstating test results.

## 7. Overall Status

  -----------------------------------------------------------------------
  Part                    Scope                   Status
  ----------------------- ----------------------- -----------------------
  Part 1                  SSRI Architecture       Completed

  Part 2                  SSRI SDK review and     Completed with
                          build validation        documented test caveats

  Part 3                  SSRI Server review and  Completed with
                          local integration       experimental
                                                  compatibility changes

  Part 4                  Pausable UDT source     Completed with
                          review, deployment and  documented blocked
                          runtime integration     items
  -----------------------------------------------------------------------

## 8. Key Outcomes

-   Established an understanding of SSRI architecture, method discovery,
    method-path derivation, and off-chain execution.
-   Reviewed the SSRI SDK and server implementation and recorded
    build/test caveats.
-   Reused the SSRI server to invoke methods on a deployed Pausable UDT
    contract.
-   Successfully deployed the Pausable UDT contract to OffCKB devnet and
    confirmed the deployed cell is live.
-   Successfully queried contract metadata and pause status through
    SSRI.
-   Identified the external pause-data cell and proxy-lock/multisig
    prerequisites for the full Pause/Unpause transaction workflow.

## 9. Outstanding Limitations

1.  SDK workspace doctests did not all pass; the observed failures were
    associated with stale or incomplete documentation examples.
2.  `UDTPausable.enumerate_paused` returned RPC error `1003` and remains
    unvalidated.
3.  The current deployment does not configure the external pause-data
    Type Script required by the documented Pause/Unpause workflow.
4.  No Pause/Unpause transaction was signed, submitted, or committed.

------------------------------------------------------------------------

**Report scope:** Week 6 Parts 1--4 only.\
**Network evidence:** OffCKB local devnet.\
**Transaction evidence:** Pausable UDT deployment transaction committed
and output cell confirmed live.
