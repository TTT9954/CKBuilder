# iCKB Protocol State Model

## 1. Purpose

Protocol state provides the information needed to understand a user's
iCKB and CKB positions, conversion capacity, liquidity and order status.

It is read through the official SDK rather than reconstructed from
isolated cells without the protocol's accounting rules.

## 2. State fields

Important reviewed state fields include:

| Field | Interpretation |
|---|---|
| ckbNative | Native CKB position |
| ckbCollectable | CKB available to collect |
| ckbConverting | CKB currently in conversion |
| ickbNative | Native iCKB position |
| ickbCollectable | iCKB available to collect |
| ickbConverting | iCKB currently in conversion |
| ckbConvertible | CKB-side conversion capacity |
| ickbConvertible | iCKB-side conversion capacity |
| exchangeRatio | Protocol conversion ratio |
| apyPercent | Protocol APY estimate |
| pool | Shared protocol pool information |
| orderbook | Conversion order information |
| positions | User position information |

Field interpretation and exact types must be checked against the
installed SDK version.

## 3. State transitions

A conversion may move assets through several conceptual states:

1. Available native balance.
2. Conversion request or order.
3. Pending or converting position.
4. Filled or matured position.
5. Collectable balance.
6. Collection transaction.
7. Updated native balance.

These stages must not be collapsed into a single balance value.

## 4. Pool and order-book relationship

The shared pool manages underlying CKB positions and their maturity.
The order book represents outstanding conversion demand and supply.

A user's redemption may be satisfied by matured pool liquidity,
order matching, or a combination of protocol mechanisms.

A quote does not guarantee immediate liquidity.

## 5. Snapshot consistency

When collecting evidence, record:
- Network.
- Observation timestamp.
- SDK version.
- User address or non-secret identifier.
- State fields.
- Relevant transaction hashes.
- Whether the data is before or after a transaction.

Do not combine Testnet and local Devnet snapshots.

## 6. Reconciliation

For each conversion, compare:
- Pre-transaction state.
- Quoted conversion.
- Built transaction.
- Transaction lifecycle outcome.
- Post-transaction state.
- Collectable amount.

Explain any difference using fees, partial fills, pending orders,
maturity or other protocol state transitions.

## 7. Verification boundary

The state model is documented. A live snapshot and reconciliation
exercise remain necessary before claiming runtime verification.
