# iCKB Protocol Flow

## Deposit

User CKB
  |
  v
iCKB Logic
  |
  v
NervosDAO deposit
  |
  v
Deposit receipt
  |
  v
Included block header
  |
  v
Accumulated-rate calculation
  |
  v
iCKB xUDT mint

## Withdrawal

User iCKB
  |
  v
Redemption request
  |
  v
iCKB burn
  |
  v
Shared liquidity pool
  |
  +---- Suitable matured DAO deposit
  |
  +---- Liquidity order / bot assistance
  |
  v
Collect available CKB

## Important Distinction

Ordinary xUDT transfer:
Existing iCKB cell -> Recipient iCKB cell

Protocol conversion:
Protocol transaction -> Order / protocol state transition
-> Later collection when assets become available
