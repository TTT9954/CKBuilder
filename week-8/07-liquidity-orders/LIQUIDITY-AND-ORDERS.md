# iCKB Liquidity and Orders

## 1. Objective

Understand how the iCKB protocol represents liquidity, maintains orders,
and exposes order information through its official SDK.

## 2. Protocol state

The SDK readState API exposes relevant information:

- orderBook: protocol order-book state.
- poolDeposits: deposits held by the protocol.
- feeRate: current transaction fee-rate information.
- buyLimitCkb: current CKB buy limit, when available.
- ckbConvertible: CKB actionable for conversion.
- ickbConvertible: iCKB actionable for conversion.

## 3. Order lifecycle

Study the lifecycle using the official SDK source and tests:

1. An account creates a conversion order.
2. The order becomes available to matching liquidity.
3. A counterparty or protocol liquidity fills the order.
4. Partial fills may leave an outstanding remainder.
5. Completed orders and receipts become eligible for collection.
6. Account state reflects the resulting positions and balances.

## 4. Liquidity classification

Distinguish between:

- User-owned orders.
- Protocol/system liquidity.
- Orders available for matching.
- Orders already filled or partially filled.

Do not assume every visible order is protocol-owned liquidity.
The SDK contains tests specifically covering user-owned order classification.

## 5. Fees and limits

Inspect SDK order estimation and planning logic for:

- Fee-rate calculation.
- Minimum order amounts.
- Capacity requirements.
- Buy limits.
- Partial fills and remaining orders.
- Transaction funding constraints.

## 6. SDK investigation

Primary areas:

- sdk/src/order
- sdk/src/estimate
- sdk/src/state.ts
- sdk/src/build.ts
- sdk/test order, liquidity and estimate suites

## 7. Practical exercise

Use the read-only SDK example to inspect protocol state.
Do not sign or broadcast transactions.

## 8. Safety

- Re-read state before constructing a real order.
- Never assume displayed liquidity guarantees execution.
- Never expose private keys.
- Keep Testnet and Devnet evidence separate.
- Record transaction hashes only after verification.
