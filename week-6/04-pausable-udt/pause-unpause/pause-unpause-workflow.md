# Pause / Unpause Workflow

## Design
Pausable UDT maintains paused user lock script hashes in UDTPausableData.

The contract supports:
- In-contract pause list, configured in contract code.
- External pause list, stored in an external data cell.
- Chained external pause-data cells through next_type_script.

## Pause
1. Prepare a transaction input that provides the required proxy-lock context.
2. Encode the target lock script hashes as a Molecule vector of Byte32.
3. Call UDTPausable.pause through SSRI.
4. Decode the returned Molecule transaction.
5. Complete required inputs, outputs, cell dependencies and witnesses.
6. Sign with the proxy lock's authorized multisig participants.
7. Submit and verify the transaction on-chain.

## Unpause
1. Identify the external pause-data cell containing the target lock hashes.
2. Call UDTPausable.unpause through SSRI.
3. Decode the returned transaction.
4. Complete and sign the transaction using the proxy lock authorization.
5. Submit and verify the updated pause-data cell.

## Current Deployment Status
The current deployment has no external pause-data Type Script configured.
The README describes Pause/Unpause as available only when using an external
pausable-data cell. Therefore, no Pause/Unpause transaction has been
claimed as executed or committed.

## Authorization Notes
The README describes a proxy-lock cell protected by Multisig.
The SSRI method returns a transaction; it does not sign or submit it.
The pause/unpause methods must not be treated as independently authorizing
an administrator merely because the method can be invoked.
