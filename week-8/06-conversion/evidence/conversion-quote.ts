import { ccc } from "@ckb-ccc/core";
import { ickb } from "@ickb/sdk";

/**
 * Read-only conversion quote.
 * Does not build, sign, or broadcast a transaction.
 */
export async function previewConversion(
  signer: ccc.Signer,
  direction: ickb.ConversionDirection,
  amount: bigint,
): Promise<void> {
  const state = await ickb.readState(signer);

  console.log("Direction:", direction);
  console.log("Exchange ratio:", state.exchangeRatio.toString());
  console.log("APY:", state.apyPercent.toFixed(2), "%");

  const quote = ickb.quoteConversion(
    state.exchangeRatio,
    direction,
    amount,
  );

  if (!quote.ok) {
    console.log("Quote rejected:", quote.reason);
    return;
  }

  console.log(
    "Input:",
    ccc.fixedPointToString(amount),
    direction === "ckb-to-ickb" ? "CKB" : "iCKB",
  );

  console.log(
    "Estimated output:",
    ccc.fixedPointToString(quote.convertedAmount),
    direction === "ckb-to-ickb" ? "iCKB" : "CKB",
  );
}
