# WEEK 8 REPORT — iCKB Ecosystem & Development

## 1. Overview

Week 8 focused on understanding the iCKB protocol, studying its economics and smart contracts, integrating the official SDK, and investigating protocol state, conversion, liquidity, orders, testing, and security.

**Curriculum:** 8 classes  
**Project:** iCKB — Inflation-Protected CKB  
**SDK repository:** https://github.com/ickb/stack  
**SDK source commit:** `92d7178bad89071a09563c6e70e00548a911c675`

## 2. Curriculum Summary

| Class | Subject | Main activities |
|---|---|---|
| 01 | iCKB Architecture | Protocol architecture, components, and lifecycle |
| 02 | iCKB Economics | Exchange ratio, APY, liquidity, and economic calculations |
| 03 | iCKB Smart Contracts | Contract architecture and Rust test investigation |
| 04 | Official iCKB SDK | Repository setup, SDK architecture, and integration |
| 05 | Protocol State | State reading, pool information, APY, and protocol statistics |
| 06 | Conversion | CKB-to-iCKB and iCKB-to-CKB conversion workflows |
| 07 | Liquidity and Orders | Order book, matching, liquidity classification, and fees |
| 08 | Testing and Security | Regression testing, validation, signer behavior, and security review |

## 3. Technical Results and Evidence

### Class 01 — iCKB Architecture
- Studied the iCKB architecture and protocol flow.
- Prepared architecture documentation and diagrams.
- Recorded repository and whitepaper references.

### Class 02 — iCKB Economics
- Studied the economic model and exchange-ratio concepts.
- Prepared calculation documentation and templates.
- Reviewed the relationship between CKB deposits, iCKB value, and protocol liquidity.

### Class 03 — iCKB Smart Contracts
- Investigated the Rust smart-contract implementation and test environment.
- Executed the contract test suite.

Recorded test result:
- 266 passed
- 0 failed
- 2 ignored

The ignored tests require extended exhaustive execution or mainnet fixtures. A separate saved test log was not verified.

### Class 04 — Official iCKB SDK
- Cloned and investigated the official SDK.
- Studied the SDK migration to CCC.
- Investigated SDK modules, tests, and integration structure.
- Fixed several interface test configuration issues.

The entire SDK suite was not established as passing. A remaining Node runtime configuration test issue was recorded.

### Class 05 — Protocol State
Studied `ickb.readState(signer)` and protocol state information, including:
- Exchange ratio and APY.
- CKB and iCKB convertible balances.
- Pool deposits and order book.
- Fee rate and deposit capacity.
- State tip and block anchoring.

**Verified test evidence:**
- 12 test files passed.
- 33 tests passed.
- Exit code: 0.

### Class 06 — Conversion
Studied:
- CKB-to-iCKB conversion.
- iCKB-to-CKB conversion.
- Conversion quotes and exchange ratios.
- Deposit limits, order creation, and withdrawal selection.

The practical deliverables and test execution still require final verification.

### Class 07 — Liquidity and Orders
Prepared documentation and a read-only liquidity inspection example.

Studied:
- Order cells and order metadata.
- Order matching and partial fills.
- Liquidity classification.
- Fees and minimum order amounts.
- Order scanning and resolution.

**Recorded test execution:** exit code 0. The test log exists. The final test count and documentation contents have not yet been independently verified.

### Class 08 — Testing and Security
Reviewed security-sensitive SDK behavior:
- Combined signer consistency and connection state.
- Account lock filtering.
- Order ratio and boundary validation.
- Transaction construction and failure handling.
- DAO maturity and stale-block protection.
- Withdrawal selection.
- Integer encoding bounds.
- Verified client header and cell provenance.

**Verified SDK regression results:**
- 68 test files passed.
- 299 tests passed.
- 0 failed.
- Duration: 18.16 seconds.
- Exit code: 0.

This result applies to the `@ickb/sdk` Vitest project. It is not a formal security audit.

## 4. Overall Technical Skills Developed

By completing the eight-class curriculum, the project covered:

1. Understanding iCKB protocol architecture and economics.
2. Reading and interpreting smart-contract source code.
3. Working with the official iCKB SDK and CCC.
4. Retrieving and analyzing protocol state.
5. Understanding conversion and withdrawal workflows.
6. Investigating order matching and liquidity.
7. Running automated regression tests.
8. Reviewing validation, signer behavior, and transaction safety.
9. Recording technical evidence and distinguishing verified results from incomplete work.

## 5. Evidence and Verification Status

| Area | Recorded status |
|---|---|
| Class 01 documentation | Prepared |
| Class 02 documentation | Prepared |
| Class 03 contract tests | 266 passed, 2 ignored |
| Class 04 SDK setup | Completed; full suite not confirmed |
| Class 05 state tests | 12 files / 33 tests passed |
| Class 06 conversion | Documentation and practical evidence require verification |
| Class 07 liquidity tests | Exit code 0; final summary requires verification |
| Class 08 SDK regression tests | 68 files / 299 tests passed |

## 6. Important Limitations

- Passing tests do not guarantee the absence of vulnerabilities.
- No independent penetration test or formal security audit is claimed.
- No live transaction broadcast or successful production deployment is claimed by this report.
- Testnet and local Devnet evidence must remain separate.
- Any incomplete or unverified practical work must not be represented as completed.

## 7. Conclusion

Week 8 established a structured understanding of the iCKB ecosystem, from protocol architecture and economics through smart contracts, SDK integration, state analysis, conversion, liquidity, order matching, and security-focused testing.

The strongest verified automated testing evidence includes:
- 266 smart-contract tests passed, with 2 ignored.
- 33 protocol-state SDK tests passed.
- 299 SDK regression tests passed in Class 08.

**Final curriculum boundary: Class 08.**

**Overall result:** The eight-class learning and investigation curriculum has been carried out, with some practical deliverables and earlier class evidence still requiring final verification before the entire Week 8 project can be declared fully complete.