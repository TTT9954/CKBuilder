# Pausable UDT Transaction Workflow

## Contract Deployment
- Network: OffCKB devnet
- Deployment transaction:
  0xa5e26e085440f77e39731715733e31195283678c76da90ffe2199a8b0c13a408
- Output index: 0
- Commit block: 0x6720 (26400)
- Deployment status: committed
- Deployed cell status: live

## SSRI Invocation
The Part 3 SSRI server is configured for OffCKB:
- CKB RPC: http://127.0.0.1:8114
- SSRI endpoint: http://127.0.0.1:9090
- JSON-RPC method: run_script_level_code

Invocation parameters:
1. Contract deployment transaction hash.
2. Cell output index (JSON integer).
3. SSRI method path followed by encoded method arguments.

SSRI execution is off-chain. It does not commit the returned transaction.

## Transaction Lifecycle
1. Invoke the SSRI method.
2. Inspect and decode returned Molecule transaction bytes.
3. Add required cell inputs, outputs, cell deps and witnesses.
4. Sign transaction using the required lock authorization.
5. Submit transaction to CKB RPC.
6. Query transaction status.
7. Verify resulting live cells and cell data.

## Current Scope
Metadata and pause-status queries have been exercised.
No token transfer, mint, pause or unpause transaction is claimed as
committed by this workflow.
