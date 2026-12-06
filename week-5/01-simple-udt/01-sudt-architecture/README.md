# sUDT Architecture

## 1. Standard
Simple User Defined Token (sUDT), defined in RFC 0025.

## 2. Cell Structure
- Capacity: CKB occupied by the Cell.
- Lock Script: Controls who can spend the Cell.
- Type Script: Validates sUDT rules.
- Data: Stores the token amount as uint128.

## 3. Main Operations
- Issue: Create new tokens.
- Transfer: Transfer tokens between Cells.

## 4. Token Accounting
For ordinary transfers, total input token amount
must equal total output token amount.

Authorized issuance is handled separately.

## 5. TTR Project
Token name: Tu Tran Token
Symbol: TTR
Standard: sUDT
Network: OffCKB local devnet
Initial supply: 10,000 TTR

## 6. Transfer Example
Alice: 1,000 TTR
Bob: 500 TTR

Alice transfers 300 TTR to Bob.

Alice after: 700 TTR
Bob after: 800 TTR

Total supply: 1,500 TTR.
