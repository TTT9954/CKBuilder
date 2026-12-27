# Official iCKB SDK Workflow

## 1. Initialize the public testnet client

```typescript
import * as ccc from "@ckb-ccc/core";
import * as ickb from "@ickb/sdk";

const client = await ccc.ClientPublicTestnet.open({
  cache: new ccc.ClientCacheMemory(ickb.CACHE_SIZES),
});
```

## 2. Read protocol state

```typescript
const state = await ickb.readState(signer);
```

Preserve the returned state object intact. Do not manually construct
partial state objects for transaction building.

## 3. Quote a conversion

```typescript
const quote = ickb.quoteConversion(
  state.exchangeRatio,
  direction,
  amount,
);
```

Use the actual direction and amount types defined by the installed
SDK version. Record the quote and observation time.

## 4. Build the transaction

```typescript
const built = await ickb.buildConversionTransaction(
  signer,
  state,
  direction,
  amount,
);
```

## 5. Commit and monitor

```typescript
for await (const outcome of ickb.commitTransaction(signer, built)) {
  console.log(outcome);
}
```

Possible lifecycle outcomes include:
- sent
- pending
- committed
- inputs-pending
- not-signed
- expired
- abandoned
- rejected

`sent` does not mean `committed`.

## 6. Additional SDK capabilities

- `ickb.readHistory(...)`
- `ickb.worthCurve("mainnet")`
- `amount = 0n` can collect available assets in supported workflows.

## 7. UDT transaction dependencies

For transactions that spend or create iCKB xUDT cells, the SDK workflow
may require the known xUDT script dependency and UDT input completion.
Follow the installed SDK examples and version-specific interfaces.

## 8. Security rules

- Never expose private keys or mnemonics.
- Verify network and signer before signing.
- Inspect transaction inputs, outputs and dependencies.
- Distinguish Testnet from local Devnet.
- Record transaction hashes only after retrieving them.
- Confirm committed status before reporting success.

## Verification boundary

This is an API workflow reference. Compilation, signing and network
submission must be verified against the installed package version.
