# iCKB Economics

## 1. Economic model

iCKB is an xUDT representation of value associated with CKB deposited
through the iCKB protocol. Its economic value is influenced by the
underlying DAO positions, accumulated rate, protocol accounting,
conversion demand and available liquidity.

It is not a fixed-price stablecoin.

## 2. Two different prices

**Protocol conversion value:** The value calculated by protocol state
and conversion logic.

**Market price:** The price at which participants are willing to trade
iCKB. It can differ from protocol conversion value.

A difference between these values can arise from liquidity, order-book
depth, execution delays, fees and market demand.

## 3. Yield and accumulated value

DAO accumulated-rate changes affect the underlying value of eligible
CKB positions. The protocol must account for the value of pooled
positions and the iCKB supply.

APY is a variable estimate, not a guaranteed return. It must be read
from the relevant protocol state and interpreted with its observation
period and assumptions.

## 4. Conversion directions

### CKB to iCKB
A user requests iCKB in exchange for CKB. The protocol creates or
processes a conversion order. Bot inventory and subsequent deposits
may be involved in filling demand.

### iCKB to CKB
A user requests CKB in exchange for iCKB. Matured pool liquidity may
satisfy part of the request. Remaining demand can depend on order
matching and DAO withdrawal maturity.

Conversion and collection may be separate operations.

## 5. Fees and execution

The reviewed protocol configuration documented a 0.01% bot fee in
November 2026. This is a configuration observation, not a permanent
protocol guarantee. Verify the active configuration before calculating
a current quote.

A quote, submitted transaction, pending transaction and committed
transaction are distinct states.

## 6. Economic risks

- Market price can differ from protocol conversion value.
- DAO yield varies over time.
- Redemption can be delayed by maturity and liquidity.
- Orders may be partially filled or remain unfilled.
- Fees and execution conditions affect realized value.
- Protocol state and market data can change between quote and execution.

## 7. Calculation framework

For an actual conversion, record:

- Amount submitted.
- Direction.
- Exchange ratio used.
- Quoted output.
- Fee assumptions.
- Order execution result.
- Amount eventually collected.

Do not substitute an illustrative ratio for a live protocol quote.

## 8. Conclusion

iCKB economics combines underlying CKB value, DAO accumulated value,
protocol conversion rules, fees, liquidity and market demand.
The protocol conversion ratio must not be confused with a guaranteed
market price or guaranteed APY.
