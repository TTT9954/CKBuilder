# RGB++ Architecture

## 1. Overview

RGB++ is an asset issuance and extension protocol that combines Bitcoin's UTXO-based security with Nervos CKB's programmable Cell model.

It enables Bitcoin-based assets to support advanced smart contract functionality without modifying Bitcoin's consensus rules.

The protocol establishes an isomorphic binding between Bitcoin UTXOs and CKB Cells.

## 2. Core Architecture

RGB++ consists of two primary blockchain layers:

### Bitcoin Layer

Bitcoin provides:
- Native UTXO ownership.
- Single-use seal mechanism.
- Transaction ordering and consensus security.
- Cryptographic commitments through OP_RETURN.
- Ownership transfer through UTXO spending.

### CKB Layer

CKB provides:
- Cell-based asset state management.
- Programmable lock and type scripts.
- Smart contract execution through CKB-VM.
- Transaction validation.
- A public and verifiable state database.

## 3. Isomorphic Binding

Isomorphic binding establishes a one-to-one correspondence between Bitcoin UTXOs and CKB Cells.

| Bitcoin | CKB |
|---|---|
| UTXO | Cell |
| OutPoint | Ownership reference |
| UTXO spending | Cell consumption |
| New UTXO | Corresponding new Cell |
| Bitcoin locking conditions | CKB RGB++ lock constraints |

Bitcoin UTXOs determine asset ownership, while CKB Cells maintain asset state and programmable validation logic.

This design synchronizes ownership changes across both chains.

## 4. Single-Use Seal

A Bitcoin UTXO acts as a single-use seal.

The seal can only be consumed once because Bitcoin consensus prevents double-spending.

When an RGB++ asset is transferred:
1. The previous UTXO is consumed.
2. A new Bitcoin UTXO is created.
3. The corresponding CKB Cell state is updated.
4. The ownership relationship is maintained through isomorphic binding.

## 5. RGB++ Transaction Workflow

A typical RGB++ transaction consists of four stages.

### Stage 1: Off-chain Pre-computation

- Construct the corresponding CKB transaction.
- Prepare Bitcoin UTXOs.
- Calculate the RGB++ commitment.
- Prepare transaction structures.

### Stage 2: Bitcoin Transaction

- Construct the Bitcoin transaction.
- Include the RGB++ commitment through OP_RETURN.
- Spend the previous UTXO.
- Create the new ownership UTXO.

### Stage 3: CKB Transaction

- Construct the final CKB transaction.
- Update RGB++ asset state.
- Bind the new Bitcoin UTXO to the corresponding CKB Cell.

### Stage 4: On-chain Verification

- Verify Bitcoin transaction inclusion.
- Validate the commitment.
- Check ownership transitions.
- Execute CKB lock and type scripts.

## 6. CKB Smart Contract Integration

CKB provides programmable execution through its RISC-V-based CKB-VM.

RGB++ can leverage:

- Lock scripts for ownership validation.
- Type scripts for asset-specific rules.
- Cell data for asset state.
- Cell dependencies for contract execution and verification.

This allows RGB++ assets to support advanced applications such as decentralized exchanges, liquidity protocols and token-based applications.

## 7. Bitcoin SPV Verification

Bitcoin SPV provides a lightweight mechanism to verify Bitcoin transaction inclusion without requiring a complete Bitcoin node.

RGB++ uses Bitcoin transaction and block information to support verification of corresponding Bitcoin operations on CKB.

This strengthens the relationship between Bitcoin transaction history and CKB asset state.

## 8. Key Advantages

- Preserves Bitcoin's native consensus security.
- Enables programmable asset functionality.
- Supports synchronized Bitcoin and CKB state transitions.
- Provides transparent on-chain state management.
- Enables composable smart contract applications.
- Avoids requiring a centralized Bitcoin custodian.

## 9. Implementation Roadmap

The practical implementation will focus on:

1. RGB++ SDK architecture.
2. Bitcoin wallet and UTXO integration.
3. CKB client and Cell integration.
4. RGB++ lock and type scripts.
5. RGB++ xUDT asset issuance.
6. Bitcoin and CKB asset transfers.
7. Transaction verification using SPV.

## 10. Conclusion

RGB++ combines Bitcoin's UTXO security model with CKB's programmable Cell architecture through isomorphic binding.

Bitcoin provides ownership security and transaction commitments, while CKB provides asset state management and smart contract execution.

This architecture enables a programmable asset ecosystem built around Bitcoin without modifying Bitcoin's foundational protocol.