# iCKB Conversion

## 1. Overview

The iCKB SDK supports two conversion directions:

- CKB to iCKB: the wallet places a buy order using CKB.
- iCKB to CKB: the wallet uses eligible withdrawal deposits and may place an order for the remaining amount.

## 2. CKB to iCKB

1. Read protocol and wallet state with `ickb.readState(signer)`.
2. Inspect `state.ckbConvertible` for the current maximum actionable CKB.
3. Calculate the expected output using `ickb.quoteConversion`.
4. Build the conversion transaction with `ickb.buildConversionTransaction`.
5. Review the result, order, capacity requirements and fees.
6. Sign and submit only after explicit user approval.

The buy limit and deposit cap can constrain the order. A request exceeding the current buy limit is rejected.

## 3. iCKB to CKB

1. Read current protocol state.
2. Check available iCKB and eligible pool deposits.
3. Quote the expected conversion amount.
4. Build the withdrawal and/or order transaction.
5. Review withdrawal maturity, funding and transaction requirements.
6. Sign and submit only after explicit user approval.

The SDK tests demonstrate greedy selection of eligible deposits, prioritizing earlier-maturing withdrawals.

## 4. SDK API

- `ickb.readState(signer)`
- `ickb.quoteConversion(exchangeRatio, direction, amount)`
- `ickb.buildConversionTransaction(signer, state, direction, amount)`
- `ickb.commitTransaction(signer, built)`

`commitTransaction` is the submission/confirmation workflow. It is intentionally excluded from the read-only practical exercise.

## 5. Important failure conditions

The SDK can report:

- `unrepresentable`
- `amount-too-small`
- `nothing-to-collect`
- `insufficient-ckb`
- `insufficient-ickb`
- `exceeds-one-transaction`
- `exceeds-buy-limit`
- `insufficient-capacity`
- `inputs-pending`

Always inspect the result before proceeding.

## 6. Safety

- Never hard-code private keys or recovery phrases.
- Never broadcast during the read-only exercise.
- Re-read state before building a real transaction.
- Keep Testnet and Devnet evidence separate.
- Do not treat a quote as a guaranteed execution price or completed conversion.

## 7. Source references

Official SDK:
- `sdk/examples/convert.ts`
- `sdk/src/build.ts`
- `sdk/src/conversion/plans.ts`
- `sdk/src/conversion/types.ts`
- `sdk/src/order/conversion.ts`

Conversion tests:
- `sdk/test/conversion/deposits_and_limits`
- `sdk/test/conversion/planning`
- `sdk/test/conversion/properties`
- `sdk/test/conversion/withdrawal_quotes`
