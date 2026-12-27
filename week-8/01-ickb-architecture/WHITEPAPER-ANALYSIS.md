# Class 01 - Whitepaper Source Analysis

## 1. Source Information

Repository: https://github.com/ickb/whitepaper
Inspected commit:
cba8d1ca4a69df40843ef27b3c787481c6b37ee6

Source: source/README.md

## 2. iCKB Definition

iCKB means Inflation-Protected CKB.

It represents value associated with CKB deposited in NervosDAO.
It is an xUDT that can be held, transferred and traded.

The protocol pools DAO deposits so users do not need to wait
for their own individual deposit to mature before requesting
liquidity from the pool.

## 3. Exchange Rate

The whitepaper defines the iCKB/CKB exchange rate using the
NervosDAO accumulated rate recorded in block headers.

At genesis:

AR_0 = 10^16

The documented relationship is:

100,000 iCKB = 100,000 CKB * AR_n / 10^16

This calculation excludes occupied cell capacity.

The market price of iCKB can differ from the protocol
conversion rate.

## 4. Standard Deposit

The documented standard deposit size is:

100,000 iCKB

Documented example:

- Occupied capacity: 82 CKB
- Total cell capacity: 100,082 CKB
- Unoccupied capacity: 100,000 CKB

The whitepaper describes these unoccupied-capacity limits:

- Minimum: 1,000 CKB
- Maximum: 1,000,000 CKB

For deposits exceeding the standard size, the depositor
receives only 90% of the iCKB amount exceeding the standard
deposit size.

These are whitepaper values and must be checked against
the inspected contract implementation.

## 5. Deposit Phase 1

The user deposits CKB into a NervosDAO cell controlled by
the iCKB Logic lock.

A receipt is created.

The receipt records:

- deposit_quantity: Uint32
- deposit_amount: Uint64

The receipt accounts for a group of same-size deposits.

The protocol uses the receipt to track deposits before
their exact iCKB amount can be calculated.

## 6. Deposit Phase 2

The protocol waits until the deposit transaction's block
header is available.

The accumulated rate is then used to calculate the iCKB
value represented by the receipt.

The receipt is converted into iCKB xUDT.

The whitepaper specifies:

- HeaderDeps must include the relevant deposit block header.
- CellDeps must include the iCKB dependency group.
- xUDT owner mode is enabled.
- The owner-mode flag is documented as 0x80000000,
  encoded little-endian as 0x00000080.

## 7. Withdrawal

The first transaction:

- Requests withdrawal from protocol-controlled deposits.
- Burns the corresponding iCKB tokens, receipts or both.
- Creates NervosDAO phase-1 withdrawal cells.

The second transaction:

- Performs the NervosDAO second withdrawal step.
- Must respect the DAO maturity requirement.

The whitepaper describes a 180-epoch DAO cycle.

## 8. Owned Owner Script

The CKB node requires the lock scripts of a NervosDAO
deposit cell and its phase-1 withdrawal cell to have the
same serialized size.

The Owned Owner Script pairs:

1. An owned cell representing the withdrawal request.
2. An owner cell controlled by the user's lock.

The documented relationship is:

owned_index = owner_index + owned_distance

Both cells must be consumed together.

## 9. Limit Order Script

The Limit Order Script supports exchange orders and
partial matching.

It has three operation types:

1. Mint
2. Match
3. Melt

The order cell is paired with a master cell.

The master cell controls the order.

The whitepaper describes compatibility with sUDT and
xUDT conventions under its stated data and witness rules.

## 10. Liquidity and Low-Liquidity Exit

The whitepaper describes a preferred withdrawal strategy:

1. Withdraw available whole deposits.
2. Use a limit order for unmatched iCKB.
3. If necessary, use a receipt top-up strategy.

The receipt top-up strategy requires additional CKB,
transactions, time and fees.

It is a fallback, not an instant withdrawal mechanism.

## 11. Security Considerations

### Unsigned Lock Witnesses

The whitepaper identifies witness malleability concerns
for scripts used as both a cell lock and a type script.

Transactions must not rely on freely tamperable witness
data for these script operations.

### Limit Order Confusion Attack

An attacker may create an order sharing a master cell
with an existing order.

A frontend must not trust an order/master relationship
without verifying the order's origin and parameters.

### Audit Information

The whitepaper reports:

- Internal review.
- ScaleBit external audit in September 2024.
- Subsequent team security testing, fuzzing and
  historical transaction replay.

The whitepaper identifies the limit-order confusion
attack as an issue capable of stranding funds.

## 12. Deployment Architecture

The documented dependency group contains:

- iCKB Logic
- Limit Order
- Owned Owner
- xUDT
- Secp256k1 Blake160
- NervosDAO
- Secp256k1 Data

The whitepaper describes a non-upgradable deployment.

Deployment hashes and script hashes must be checked
against the intended network before use.

## 13. Source Verification Status

Whitepaper repository: inspected.
Whitepaper commit: recorded.
Contract source: pending detailed inspection.
SDK source: pending verification.
Runtime execution: not performed in this class.

## 14. Conclusion

iCKB combines NervosDAO deposits, receipt accounting,
xUDT minting and burning, ownership pairing and limit
orders.

The architecture separates deposit accounting from
token minting because the deposit block header is needed
to calculate the accumulated-rate conversion.

Liquidity is shared across DAO deposits, but withdrawal
still depends on DAO maturity and available liquidity.
