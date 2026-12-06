# WEEK 5 REPORT — CKB Ecosystem & Advanced Applications

**Period:** December 2026  
**Project:** CKB Learning Program  
**Working directory:** `E:\CKB\CKBuilder\week-5`

## 1. Class 1 — Simple User Defined Token (sUDT)

**Progress: Reached `03-sudt-deployment`.**

### Learning progress

| Section | Status |
|---|---|
| `01-sudt-architecture` | Completed |
| `02-sudt-source-code` | Completed |
| `03-sudt-deployment` | Current stopping point |

### Topics studied

- Reviewed the Simple UDT architecture and RFC 0025.
- Studied how CKB Cells represent token balances.
- Reviewed the roles of Lock Scripts and Type Scripts.
- Explored the sUDT source code and its token validation logic.
- Reached the sUDT deployment section and studied the deployment workflow.

---

## 2. Class 2 — Nervos DAO

**Progress: Practical workflow completed through end-to-end validation, with final withdrawal pending maturity.**

### 2.1 DAO Architecture

Studied:

- Nervos DAO protocol architecture.
- DAO Type Script and its validation rules.
- Deposit, prepare withdrawal, and final withdrawal stages.
- DAO block-header fields and secondary issuance compensation.

The DAO header `dao` field contains four 64-bit values:

| Field | Meaning |
|---|---|
| `C` | Total issuance |
| `AR` | Accumulated rate |
| `S` | Unissued secondary issuance |
| `U` | Occupied capacity |

The withdrawal calculation studied was:

\[
\text{Withdrawable capacity}
=
\text{Occupied capacity}
+
\frac{(\text{Deposit capacity}-\text{Occupied capacity})\times AR_{\text{withdraw}}}
{AR_{\text{deposit}}}
\]

### 2.2 DAO System Script Inspection

Used:

```powershell
ckb-cli util genesis-scripts --output-format json
```

Verified the DAO Type Script configuration:

```text
Code Hash:
0x82d76d1b75fe2fd9a27dfbaa65a039221a380d76c926f378d3f81cf3e7e13f2e

Hash Type: type
Args: 0x
```

Inspected the DAO contract cell in genesis and extracted its deployed binary.

- Binary size: 8,096 bytes.
- Verified the binary's CKB data hash against the on-chain cell data hash.
- Used the upstream `dao.c` source as a reference for understanding the contract logic.

### 2.3 DAO Deposit

Successfully deposited 900 CKB on the local development network.

| Item | Value |
|---|---|
| Network | `ckb_dev` |
| Capacity | 900 CKB |
| Status | Committed |
| Block number | 18,623 |
| Transaction hash | `0x30c370b169d5fe6599bcbda390ce64b13f3314a633b9393a86e9bb6197923472` |
| DAO data | `0x0000000000000000` |

### 2.4 DAO Prepare Withdrawal

Successfully executed the prepare withdrawal transaction.

| Item | Value |
|---|---|
| Status | Committed |
| Block number | 19,287 |
| Capacity | 900 CKB |
| Transaction hash | `0x6e91c58c2c52daa0723639ae062ff51077db5673c4b3285abca5fecf370af74e` |
| Prepared cell index | 0 |
| DAO data | `0xbf48000000000000` |

The DAO data is a little-endian integer representing the original deposit block number:

```text
0xbf48000000000000 = 18623
```

### 2.5 DAO Transaction Analysis

Saved and inspected:

```text
04-dao-transaction-analysis/
├── deposit-transaction.json
└── prepare-transaction.json
```

Analyzed:

- Transaction inputs and outputs.
- Cell capacities.
- Lock Scripts and Type Scripts.
- DAO cell data.
- Cell dependencies and header dependencies.
- Transaction status and block information.

### 2.6 DAO Validation Tests

Created a Rust validation project using:

```toml
[dependencies]
ckb-testtool = "0.15.1"
```

Project structure:

```text
05-dao-validation-tests/
├── dao.c
├── dao-genesis.bin
├── hash-check/
└── dao-tests/
```

Validation results:

| Test | Result |
|---|---|
| Valid DAO deposit with zero data | PASS |
| DAO deposit with non-zero data | PASS — correctly rejected |
| Valid DAO prepare withdrawal | PASS |
| Incorrect deposit block number in withdrawing cell | PASS — correctly rejected |

**Result: 4 validation tests passed.**

The test project uses `ckb-testtool 0.15.1`, which resolves CKB libraries version 0.200.0.

### 2.7 DAO Practical Lab

Created and populated the following structure:

```text
06-dao-practical-lab/
├── 01-deposit-workflow/
│   └── deposit-transaction.json
├── 02-prepare-withdrawal/
│   └── prepare-transaction.json
├── 03-withdrawal-maturity/
│   └── maturity-check.json
├── 04-final-withdrawal/
│   └── withdrawal-readiness.json
├── 05-query-and-monitoring/
│   └── dao-monitoring.json
└── 06-end-to-end-validation/
    └── dao-end-to-end-validation.json
```

### 2.8 Maturity and Prepared Cell Verification

At the recorded snapshot:

| Item | Value |
|---|---:|
| Current tip block | 20,489 |
| Current epoch | 11 |
| Current epoch index | 1,489 / 1,800 |
| Required maturity epoch | 190 |
| Required maturity index | 1,423 |
| Prepared cell status | LIVE |
| Prepared cell capacity | 900 CKB |

RPC confirmed that the prepared cell was live, with 900 CKB capacity and DAO data `0xbf48000000000000`.

The prepared cell remained unspent at the recorded snapshot.

**Final withdrawal status:** Pending maturity. The maturity condition had not yet been reached at the recorded snapshot. The current tip and prepared-cell status must be checked again before executing the final withdrawal.

---

## 3. Overall Results

| Area | Result |
|---|---|
| sUDT Architecture | Completed |
| sUDT Source Code | Completed |
| sUDT Deployment | Reached |
| Nervos DAO Architecture | Completed |
| DAO Deposit | Committed |
| DAO Prepare Withdrawal | Committed |
| DAO Transaction Analysis | Completed |
| DAO Validation Tests | 4 tests passed |
| DAO Practical Lab | Completed through end-to-end validation |
| DAO Final Withdrawal | Pending maturity |

## 4. Conclusion

Week 5 covered the Simple UDT architecture, source code, and deployment learning stage, followed by an in-depth practical study of Nervos DAO.

The DAO practical work successfully demonstrated deposit and prepare withdrawal transactions on the local CKB development network, transaction and cell inspection, script validation, and prepared-cell monitoring.

The prepared DAO cell remains live at the recorded snapshot. The final withdrawal is pending until the protocol maturity condition is satisfied.

**Week 5 progress:**
- **Class 1:** reached `03-sudt-deployment`.
- **Class 2:** completed the DAO practical workflow through end-to-end validation, with final withdrawal pending maturity.