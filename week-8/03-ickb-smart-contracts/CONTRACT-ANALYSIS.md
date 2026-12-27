# iCKB Smart Contract Analysis

## 1. iCKB Logic

Responsibilities:
- Classify deposit and receipt cells.
- Account for deposited and receipted quantities.
- Validate receipt/deposit relationships.
- Enforce amount conservation.
- Apply soft-cap accounting rules.

Reviewed source files:
- `ickb_logic/src/entry.rs`
- `ickb_logic/src/celltype.rs`
- `ickb_logic/src/constants.rs`

Important reviewed behavior:
- Amount mismatch is rejected.
- Deposit and receipt counts are checked.
- Receipt quantities must be valid.
- Deposit bounds and soft-cap behavior affect accounting.

Selected test review identified receiptless deposit and split-receipt
accounting concerns. These findings require controlled reproduction
and should not be presented as proof of an exploitable live-system loss.

## 2. Owned Owner

Responsibilities:
- Associate DAO withdrawal-request cells with owner cells.
- Validate the required pair structure.
- Encode the relationship using an owner distance.

Reviewed source:
- `owned_owner/src/entry.rs`

Selected tests show:
- Some malformed pairings are rejected.
- DAO index constraints block certain cross-wiring layouts.
- Weak lock authorization can permit owner reassignment in tested
  scenarios.
- Sighash-protected authorization provides stronger output binding.

## 3. Limit Order

Responsibilities:
- Mint order cells.
- Match order cells.
- Melt completed or consumed order cells.
- Validate order information and progression.

Reviewed source:
- `limit_order/src/entry.rs`

Validation areas:
- Action transition rules.
- Order ratio consistency.
- Minimum match requirements.
- Fulfilled-order restrictions.
- Master and order cell relationships.

Selected fake-lineage tests identified cases requiring further
validation of order-to-master association. The official SDK's lineage
checks must be retained.

## 4. Security conclusions

Positive evidence:
- Selected amount-conservation checks reject overminting.
- Selected crosswire scenarios are rejected.
- Sighash-protected locks bind authorized outputs.
- DAO header and witness validation rejects malformed withdrawals.

Concerns requiring further testing:
- Receiptless deposit accounting.
- Weak-lock recipient reassignment.
- Fake limit-order lineage and master association.

## 5. Verification boundary

This document records source analysis and selected test assertions
previously reviewed. It does not claim that the entire Rust test suite
was executed or that every finding was independently reproduced.
