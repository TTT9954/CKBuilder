# Class 01 - iCKB Architecture

## Objective

Understand the iCKB protocol architecture and its integration
with NervosDAO and the Nervos CKB ecosystem.

## Learning Outcomes

1. Explain the purpose of iCKB.
2. Understand the relationship between CKB and NervosDAO.
3. Explain the two-phase deposit lifecycle.
4. Explain the withdrawal lifecycle.
5. Identify the three principal protocol scripts.
6. Understand the shared liquidity pool.
7. Understand the difference between xUDT transfer and conversion.
8. Understand the official CCC-based SDK architecture.
9. Identify protocol security considerations.

## Technical Topics

- NervosDAO deposit mechanics.
- Accumulated rate.
- iCKB xUDT.
- iCKB Logic.
- Owned Owner.
- Limit Order.
- Deposit receipts.
- Shared liquidity pool.
- Conversion orders.
- CCC-based SDK.

## Official Source Repositories

- https://github.com/ickb/stack
- https://github.com/ickb/contracts
- https://github.com/ickb/whitepaper

## Practical Exercises

1. Clone official repositories.
2. Record Git commit hashes.
3. Inspect the SDK workspace.
4. Inspect contract source files.
5. Identify the three principal scripts.
6. Inspect the protocol documentation.
7. Document deposit and withdrawal lifecycles.
8. Produce an architecture analysis.

## Deliverables

- ICKB-ARCHITECTURE.md
- diagrams/PROTOCOL-FLOW.md
- evidence/repository-versions.txt
- evidence/source-inventory.txt
- evidence/class01-verification.txt

## Acceptance Criteria

- Understand the iCKB architecture.
- Identify the three protocol scripts.
- Explain deposit and withdrawal.
- Understand shared liquidity.
- Inspect actual official source code.
- Record reproducible source versions.

## Status

Theory: Documented
Source inspection: Pending
Practical verification: Pending
Class completion: Pending

## Class 1 Completion — Architecture and Contract Review

### Deliverables

- [x] iCKB architecture and lifecycle analysis
- [x] Whitepaper analysis
- [x] Official contract repository inventory
- [x] Core source review: `ickb_logic`, `limit_order`, `owned_owner`
- [x] Contract test inventory
- [x] Selected security test assertion review
- [x] Contract implementation and security analysis:
      `CONTRACT-IMPLEMENTATION-ANALYSIS.md`

### Key Findings

- Receiptless DAO-shaped deposits can bypass tested deposit bounds.
- Weak receipt locks can permit phase-2 recipient reassignment.
- Mixed-flow amount-conservation tests reject the reviewed overmint attempts.
- Fake limit-order lineage and foreign-token master association require
  further investigation.
- Weak-lock withdrawal batches can permit owner/claim reassignment.
- Sighash-protected input groups bind the reviewed transaction outputs.
- Owned Owner melt tests validate header metadata and outpoint-based pairing.

### Verification Status

**Source review:** Completed.

**Selected test assertion review:** Completed.

**Full test execution:** Pending execution evidence.

This class is complete as an architecture and source-analysis deliverable.
Do not interpret this status as a claim that the complete contract test suite
has passed or that the identified security concerns have been remediated.
