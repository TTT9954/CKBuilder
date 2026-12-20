# WEEK 7 REPORT --- RGB++ Protocol & SDK Implementation

## 1. Overview

Week 7 focused on studying and implementing the RGB++ protocol using the
official RGB++ SDK and the CKB ecosystem.

The work covered SDK setup, development environment configuration, RGB++
transaction construction, Bitcoin commitment verification, CKB
transaction preparation, and testnet validation.

## 2. Development Environment

-   **Repository:** RGB++ SDK
-   **SDK:** CCC RGB++ SDK
-   **Network:** CKB Testnet
-   **Bitcoin Network:** Bitcoin Testnet3
-   **Runtime:** Node.js v24.22.1
-   **Package Manager:** pnpm
-   **Language:** TypeScript / JavaScript

Development activities included: - Cloning and configuring the RGB++
SDK. - Installing workspace dependencies. - Building the SDK packages. -
Running TypeScript validation. - Testing ESM and CommonJS package
imports. - Configuring the CKB Testnet client and signer.

## 3. RGB++ SDK Architecture and Transaction Workflow

Studied and implemented the main RGB++ transaction workflow:

1.  Initialize the RGB++ environment.
2.  Configure Bitcoin and CKB clients.
3.  Prepare RGB++ transaction inputs and outputs.
4.  Construct the commitment transaction.
5.  Calculate the RGB++ commitment.
6.  Verify the commitment against the Bitcoin transaction.
7.  Inject the confirmed Bitcoin transaction ID into the CKB
    transaction.
8.  Retrieve the SPV proof.
9.  Construct the RGB++ unlock witness.
10. Complete CKB transaction capacity and fee requirements.

## 4. jUDT Token Issuance Preparation

Prepared a jUDT token issuance with the following configuration:

  Property           Value
  ------------------ -----------------------
  Token name         Just UDT
  Symbol             jUDT
  Decimals           8
  Total supply       21,000,000
  Base-unit supply   2,100,000,000,000,000
  Token standard     xUDT
  Network            CKB Testnet

The token type script arguments and transaction outputs were generated
as part of the issuance workflow.

## 5. Bitcoin Commitment Verification

The Bitcoin issuance transaction was successfully broadcast and
confirmed on Bitcoin Testnet3.

-   **Bitcoin transaction ID:**
    `c8d506efe6a8d70539cd82095dcec20d2eae1a961c5a9bfbd13d3a6ca60d809a`
-   **Confirmed block:** 5,418,149
-   **RGB++ commitment:**
    `7dfff616d55a759cc36e1dc6e8e7688217b04638f74ba273cc858ae1fe6fb523`

The calculated RGB++ commitment was compared against the commitment
stored in the Bitcoin transaction's OP_RETURN output.

**Result: PASS --- Commitment matched.**

## 6. CKB Transaction Preparation and Validation

The CKB transaction was constructed with:

-   2 transaction inputs.
-   3 transaction outputs.
-   6 cell dependencies.
-   2 witnesses.

The prepared outputs included: - RGB++-locked xUDT token output. -
Bitcoin timelock and UniqueType commitment output. - CKB capacity change
output.

Validation activities included: - Checking the original RGB++ input
cells. - Inspecting cell dependency references. - Checking cell
availability through the CKB Testnet client. - Inspecting deployment
cell data and code hashes. - Investigating historical deployment and
successor cell relationships.

The initial RGB++ input cells were confirmed live. The dependency
investigation also identified historical deployment references and
distinguished historical cell retrieval from actual live-cell
validation.

## 7. Development Tools and Technologies

-   CKB
-   RGB++
-   CCC RGB++ SDK
-   xUDT
-   Bitcoin Testnet3
-   Node.js
-   TypeScript
-   JavaScript
-   pnpm
-   Git
-   PowerShell

## 8. Conclusion

Week 7 provided practical experience with the RGB++ protocol and its
integration with the Nervos CKB ecosystem.

The work covered the preparation workflow for a Bitcoin-committed RGB++
token issuance, including SDK configuration, transaction construction,
commitment verification, SPV witness generation, and CKB transaction
validation.

The activities strengthened understanding of cross-chain transaction
workflows, UTXO-based asset representations, CKB cell dependencies, and
the relationship between Bitcoin commitments and CKB transactions.
