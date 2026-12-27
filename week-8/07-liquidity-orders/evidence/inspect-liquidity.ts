import { ccc } from "@ckb-ccc/core";
import { ickb } from "@ickb/sdk";

/**
 * Read-only inspection of iCKB protocol liquidity and order state.
 * Does not build, sign, or broadcast transactions.
 */
export async function inspectLiquidity(
  signer: ccc.Signer,
): Promise<void> {
  const state = await ickb.readState(signer);

  console.log("Tip:", state.tip);
  console.log("Exchange ratio:", state.exchangeRatio.toString());
  console.log("APY:", state.apyPercent.toFixed(2), "%");
  console.log("Fee rate:", state.feeRate);
  console.log("CKB convertible:", ccc.fixedPointToString(state.ckbConvertible));
  console.log("iCKB convertible:", ccc.fixedPointToString(state.ickbConvertible));
  console.log("Buy limit:", state.buyLimitCkb);
  console.log("Order book:", state.orderBook);
  console.log("Pool deposits:", state.poolDeposits);
}
