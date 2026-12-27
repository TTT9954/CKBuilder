# iCKB Protocol Architecture

## 1. Introduction

iCKB is a liquid representation of CKB value associated with
NervosDAO deposits.

It provides a transferable xUDT representation and a shared
liquidity mechanism.

iCKB is not conventional Proof-of-Stake validator staking.

## 2. Main Components

### CKB

Native asset of the Nervos Network.

### NervosDAO

Provides the underlying deposit and secondary issuance
compensation mechanism.

### iCKB Logic

Core protocol script responsible for protocol state
transitions, deposit receipts, minting and burning.

### iCKB xUDT

Transferable representation of iCKB.

### Owned Owner

Supports ownership pairing required by withdrawal operations.

### Limit Order

Manages conversion and liquidity orders.

### Liquidity Bot

Helps fill orders and manage liquidity across DAO deposit
maturities.

## 3. Deposit Lifecycle

### Phase 1

1. User supplies CKB.
2. Protocol manages the DAO deposit.
3. Deposit receipt is created.
4. Receipt records relevant deposit information.

### Phase 2

1. The transaction is included in a block.
2. The corresponding block header becomes available.
3. The protocol obtains the accumulated rate.
4. The protocol calculates the iCKB amount.
5. iCKB is minted.

## 4. Withdrawal Lifecycle

1. User initiates redemption.
2. iCKB is burned.
3. Protocol checks suitable matured pool deposits.
4. Liquidity orders may be used for remaining demand.
5. User collects available CKB.

Redemption is not necessarily instantaneous.

## 5. Liquidity Architecture

The protocol manages a shared pool of NervosDAO deposits.

Users do not individually own a particular DAO deposit
merely because they hold iCKB.

Pool maturity and available liquidity affect conversion
and collection.

## 6. Script Architecture

The three principal scripts are:

1. iCKB Logic
2. Owned Owner
3. Limit Order

Their source implementation and validation responsibilities
must be confirmed through official repository inspection.

## 7. Token Operations

An ordinary iCKB xUDT transfer is different from a protocol
conversion.

A conversion uses protocol-specific transaction construction,
orders and collection.

## 8. SDK Architecture

Current packages:

- @ickb/sdk
- @ckb-ccc/core

The official SDK is the integration reference.

## 9. Security

- Use official SDK order-resolution logic.
- Validate cell dependencies.
- Verify transaction outcomes.
- Distinguish sent, pending and committed.
- Never expose private keys.
- Do not assume redemption is immediate.
- Do not manually pair untrusted orders with master cells.

## 10. Verification Status

Theory: Documented.
Official repositories: Pending inspection.
Source commit hashes: Pending.
Practical execution: Pending.
