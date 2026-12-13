# Pausable UDT — SSRI Interface

## Deployed Contract
- Network: OffCKB devnet
- Transaction:
  0xa5e26e085440f77e39731715733e31195283678c76da90ffe2199a8b0c13a408
- Cell index: 0
- Type Script args:
  0x63172eaf57da8b4eae7e9b68bc318e9e38b2b605a0559b2294ef21f2644784e1

## Registered Methods
- SSRI.version
- SSRI.get_methods
- SSRI.has_methods
- UDT.name
- UDT.symbol
- UDT.decimals
- UDT.icon
- UDTPausable.is_paused
- UDTPausable.enumerate_paused
- UDT.transfer
- UDT.mint
- UDTPausable.pause
- UDTPausable.unpause

## Integration
The Part 3 SSRI server is configured to use the OffCKB RPC endpoint
and exposes run_script_level_code on localhost:9090.

Metadata and is_paused have been exercised successfully.
enumerate_paused returned RPC error 1003 and remains unvalidated.

## Pause/Unpause Prerequisite
The reference README describes pause/unpause using an external
pausable-data cell and a proxy lock protected by multisig.
The current deployment configuration does not define the external
pause-data Type Script. No pause/unpause transaction is claimed as
completed.
