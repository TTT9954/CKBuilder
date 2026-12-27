# Class 02 — iCKB Economics

## Objectives
Understand the economic model behind iCKB, including its value,
conversion pricing, DAO-derived yield, fees, liquidity and order execution.

## Topics
- iCKB as a liquid xUDT representation of pooled CKB positions.
- Protocol conversion ratio versus market price.
- Accumulated DAO value and yield accounting.
- CKB-to-iCKB and iCKB-to-CKB conversion.
- Order matching, liquidity and execution delays.
- Protocol fees and economic risks.

## Important distinctions
- iCKB is not guaranteed to trade at 1 CKB.
- Protocol conversion value is not the same as market price.
- APY is variable and must not be treated as guaranteed.
- A conversion quote is not proof of completed settlement.
- Liquidity and maturity affect redemption timing.

## SDK research references
- `worthCurve("mainnet")`
- `quoteConversion(exchangeRatio, direction, amount)`
- `exchangeRatio`
- `apyPercent`
- `ckbConvertible`
- `ickbConvertible`

## Completion boundary
Economic model and calculation documentation are prepared.
Live market quotes and executed conversions require separate evidence.
