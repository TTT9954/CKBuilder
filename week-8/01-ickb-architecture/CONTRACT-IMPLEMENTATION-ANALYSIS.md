# iCKB Contract Implementation & Security Analysis

## 1. Scope

This document records a source-level review of the official iCKB contract
implementation and selected contract tests.

Reviewed contract families:

- `ickb_logic`
- `limit_order`
- `owned_owner`

The review uses the contract source files and test assertions in
`04-ickb-smart-contracts/source/scripts/tests/src/tests`.

**Evidence status:** Source and test assertions reviewed. A successful full
test-suite execution has not yet been established by this document.

---

## 2. iCKB Architecture

iCKB is a liquid representation of CKB value associated with NervosDAO
deposits. The protocol coordinates DAO deposits, receipts, iCKB xUDT,
withdrawal requests, owner cells and limit orders.

The three principal contract families have distinct responsibilities:

| Contract | Responsibility |
|---|---|
| `ickb_logic` | Deposit/receipt accounting, conversion and amount conservation |
| `limit_order` | Order creation, matching, continuation and melting |
| `owned_owner` | Pairing DAO withdrawal-request cells with owner cells |

### Main lifecycle

1. A user deposits CKB into a protocol-managed NervosDAO deposit cell.
2. A receipt represents the deposit quantity and deposit amount.
3. Receipt conversion uses the relevant accumulated rate to determine iCKB.
4. iCKB is represented as xUDT.
5. A withdrawal burns iCKB and creates a DAO phase-1 withdrawal request.
6. After DAO maturity, the request and its corresponding owner cell are
   consumed to complete the phase-2 claim.

A protocol conversion rate should not be confused with a guaranteed market
price or guaranteed investment return.

---

## 3. Source-Level Contract Review

### 3.1 iCKB Logic

Reviewed source:

- `ickb_logic/src/entry.rs`
- `ickb_logic/src/celltype.rs`
- `ickb_logic/src/constants.rs`

Observed implementation:

- Classifies relevant cells as Deposit or Receipt.
- Calculates deposit conversion using the accumulated rate.
- Applies a 10% discount to the amount exceeding the per-deposit soft cap.
- Enforces amount conservation across iCKB, receipts and deposits.
- Checks deposit unoccupied-capacity bounds in output validation.
- Rejects zero-quantity receipts.
- Checks that deposited and receipted quantities match.

The source constants reviewed include:

| Parameter | Source value |
|---|---:|
| Minimum unoccupied capacity | 1,000 CKB |
| Maximum unoccupied capacity | 1,000,000 CKB |
| Per-deposit soft cap | 100,000 CKB |

These are source constants, not a statement that every deployed instance
necessarily uses identical parameters.

### 3.2 Limit Order

Reviewed source:

- `limit_order/src/entry.rs`

Observed implementation:

- Supports Mint, Match and Melt transitions.
- Distinguishes master cells from limit-order cells.
- Validates order information and ratios during matching.
- Checks value changes and prevents invalid decreases.
- Rejects invalid match configurations.
- Checks minimum partial-match requirements.
- Parses order action and master-outpoint information from order data.

### 3.3 Owned Owner

Reviewed source:

- `owned_owner/src/entry.rs`

Observed implementation:

- Identifies Owner cells and Owned cells.
- Requires an Owned cell to represent a DAO withdrawal request.
- Uses encoded outpoint-distance metadata to associate a withdrawal request
  with its owner cell.
- Requires exactly one Owned cell and one Owner cell for each pairing key
  on both inputs and outputs.

The reviewed implementation uses a four-byte distance field.

---

## 4. Security Test Analysis

### 4.1 Receiptless DAO-shaped deposits

Test file:

`ickb_logic/receiptless_deposit_blind_spot.rs`

Observed assertions:

- A DAO-shaped iCKB Logic deposit output can be created without a receipt.
- A later phase-1 withdrawal accepts that receiptless deposit as a
  structurally valid deposit input.
- Receiptless deposits below the configured minimum, including a zero-value
  case, can be created.
- A receiptless aggregate deposit can exceed the configured maximum.
- A separate split receipt can be used to realize the soft-cap valuation
  difference against the aggregate deposit.
- The aggregate principal remains available for the subsequent DAO
  withdrawal and phase-2 claim.
- The aggregate alone cannot mint the spread without the matching receipt.
- The oversized test demonstrates the behavior at an aggregate size of
  2,000,000 CKB and an asserted spread of 190,000 CKB.

**Assessment: confirmed validation gap in the tested contract behavior.**

The tests demonstrate that the intended deposit bounds are not enforced
against every receiptless deposit creation path. The split-receipt scenarios
also demonstrate that the soft-cap accounting behavior can be realized
through a receiptless aggregate deposit.

This is a material protocol-accounting concern. It should be investigated
against the intended economic design and deployed script versions before
assigning an exploitability or loss estimate.

Recommended follow-up:

- Enforce deposit bounds on every path that can create a protocol deposit.
- Ensure receipt/deposit accounting cannot be bypassed by creating a
  receiptless DAO-shaped output.
- Add regression tests for below-minimum, above-maximum and oversized
  aggregate deposits.
- Re-evaluate the split-receipt and aggregate-deposit accounting rule.

### 4.2 Phase-2 recipient binding

Test file:

`ickb_logic/phase2_recipient_binding.rs`

Observed assertions:

- A weakly locked receipt permits phase-2 minted iCKB to be redirected.
- A secp256k1 sighash-protected receipt binds the signed transaction outputs.
- Changing the recipient after signing causes signature verification failure.
- In a transaction combining strong and weak receipts, the strong signed
  input group binds the shared output.
- Two weakly locked receipts do not provide that signature-based binding.

**Assessment: recipient authorization depends on the input lock security.**

The contract's accounting validation does not by itself establish that the
recipient is authorized. A weak lock can permit reassignment; a correctly
used sighash lock protects the transaction outputs.

Recommended follow-up:

- Document the recipient-binding responsibility of the receipt lock.
- Require secure user-controlled locks in production flows.
- Ensure wallet and SDK construction preserve the intended recipient.
- Retain mixed strong/weak and all-weak regression tests.

### 4.3 Mixed-flow accounting

Test file:

`ickb_logic/mixed_flow_composition.rs`

Observed assertions:

- Combining a new deposit/receipt pair with an old phase-2 receipt does not
  permit an extra one-shannon mint.
- Combining deposit creation, phase-1 withdrawal and phase-2 conversion
  does not permit overminting.
- A valid transaction can compose all three contract families.
- The DAO same-index rule prevents a fresh deposit from replacing a
  withdrawal request at the original deposit index.
- A receipt and deposit created at the same accumulated rate produce no
  additional iCKB when spent together.
- A hybrid receipt/order cell must satisfy both contract rules; increasing
  the receipt quantity without backing deposits is rejected.

**Assessment: positive evidence for cross-flow amount conservation and
contract composition in the tested scenarios.**

### 4.4 Limit Order lineage and crosswiring

Test files:

- `limit_order/fake_match_lineage.rs`
- `limit_order/crosswire_blockers.rs`

Observed assertions:

- A forged match-shaped order referencing a fake master can continue
  through multiple match transitions without a real master.
- A foreign-token fake order with arbitrary order information can be melted
  against a referenced real master.
- The test then attempts to spend the legitimate order and expects failure,
  demonstrating that the legitimate order can be stranded.
- Crosswiring two real orders with different mint capacities is rejected.
- Crosswiring real orders with different match progress is rejected.
- Crosswiring real mint-state and match-state orders is rejected.
- A replay-shaped crosswire with different order information is rejected
  with `ERROR_LIMIT_ORDER_DIFFERENT_INFO`.

**Assessment: confirmed lineage and master-association concerns in the
tested synthetic scenarios, alongside positive evidence that several
real-order crosswires are blocked.**

The fake-lineage and foreign-token cases require particular attention.
The crosswire-blocker tests do not establish that every possible lineage
or master-association attack is prevented.

Recommended follow-up:

- Bind match and melt operations to verifiable mint-origin lineage.
- Validate the referenced master against the expected token and order
  identity.
- Test forged, foreign-token, phantom and replayed order shapes.
- Prefer the official SDK's validated order construction and selection
  workflow over manually assembling order/master pairs.

### 4.5 Owned Owner crosswiring

Test files:

- `owned_owner/dao_crosswiring.rs`
- `owned_owner/weak_lock_output_rebinding.rs`

Observed assertions:

- Some crosswired layouts are rejected by the DAO same-index rules.
- A weak-lock phase-1 batch can pass when DAO index rules remain satisfied,
  while assigning owner cells to different withdrawal requests.
- Later phase-2 claims follow the accepted owner-cell pairing.
- Two-way and three-way weak-lock scenarios demonstrate claim reassignment.
- A weakly locked withdrawal input can permit reassignment of its owner
  output.
- A secp256k1 sighash-protected input binds the owner outputs.
- In a mixed strong/weak batch, the signed input group binds the shared
  withdrawal outputs.
- Two weakly locked inputs do not provide that signature-based protection.

**Assessment: recipient and claim ownership integrity depend on the input
lock's authorization guarantees.**

The Owned Owner pairing mechanism validates the resulting cell relationship;
it does not replace the user's signature authorization for transaction
outputs.

Recommended follow-up:

- Use secure signature-based locks for withdrawal authorization.
- Preserve the owner output mapping when building batched withdrawals.
- Add wallet/SDK checks that verify the intended request-to-owner mapping
  before signing.

### 4.6 Owned Owner melt and witness validation

Test file:

`owned_owner/melt_pairing_and_witness.rs`

Observed assertions:

- A valid Owned Owner pair can be melted successfully.
- Trailing bytes after a valid owner-distance field are accepted.
- A misbound deposit-header index is rejected.
- A short header-index witness is rejected.
- Placing the header index in the wrong witness field is rejected.
- A truncated owner-distance field is rejected.
- Two valid pairs can be melted together even when their input positions
  are interleaved.
- Spending an Owned cell with the other pair's Owner cell is rejected.

**Assessment: positive evidence for header/witness validation and
outpoint-based pair matching in the tested cases.**

Trailing bytes are accepted after the valid distance field. This is an
encoding permissiveness observation, not by itself proof of an exploitable
condition. Canonical encoding requirements should be documented if
trailing data is not intended.

---

## 5. Overall Findings

| Area | Finding | Evidence interpretation |
|---|---|---|
| Deposit validation | Receiptless deposits bypass tested bounds | Confirmed by test assertions |
| Soft-cap accounting | Split receipt plus aggregate deposit realizes spread | Confirmed by test assertions |
| Phase-2 recipient | Weak lock allows recipient reassignment | Confirmed by test assertions |
| Sighash protection | Signed input group binds transaction outputs | Confirmed by test assertions |
| Mixed-flow accounting | Tested overmint attempts are rejected | Positive test evidence |
| Limit Order lineage | Fake lineage can advance without real master | Confirmed by test assertions |
| Limit Order melt | Foreign-token fake order can strand real order | Confirmed by test assertions |
| Real-order crosswire | Several crosswire patterns are rejected | Positive test evidence |
| Owned Owner pairing | Weak locks can rotate claim ownership | Confirmed by test assertions |
| DAO/witness validation | Tested invalid index and witness cases are rejected | Positive test evidence |

### Priority follow-up

1. Investigate and remediate the receiptless deposit validation gap.
2. Investigate limit-order fake lineage and foreign-token master association.
3. Ensure wallet/SDK flows use signature-protected locks and preserve
   recipient and owner mappings.
4. Preserve regression coverage for mixed-flow accounting, real-order
   crosswires and Owned Owner melt pairing.

---

## 6. Evidence and Limitations

Reviewed source artifacts:

- `evidence/contract-core-source.txt`
- `evidence/contract-function-index.txt`
- `evidence/contract-test-inventory.txt`
- `evidence/contract-test-function-index.csv`

Reviewed test files:

- `ickb_logic/receiptless_deposit_blind_spot.rs`
- `ickb_logic/phase2_recipient_binding.rs`
- `ickb_logic/mixed_flow_composition.rs`
- `limit_order/fake_match_lineage.rs`
- `limit_order/crosswire_blockers.rs`
- `owned_owner/dao_crosswiring.rs`
- `owned_owner/weak_lock_output_rebinding.rs`
- `owned_owner/melt_pairing_and_witness.rs`

The review is based on source and test assertions. It does not claim that
all tests were executed successfully, that every possible attack path was
tested, or that the findings have been independently reproduced against
a live deployment.

Before production deployment, compare these findings with the exact
deployed contract binaries, script hashes, SDK behavior and current protocol
configuration.
