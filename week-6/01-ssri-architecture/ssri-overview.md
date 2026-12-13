# Script-Sourced Rich Information (SSRI) — Architecture Overview

**Project:** CKB Learning Program  
**Topic:** Script-Sourced Rich Information (SSRI)  
**Network:** Nervos CKB  
**Status:** Research and Architecture Study

---

## 1. Introduction

Script-Sourced Rich Information (SSRI) is a protocol that extends the capabilities of Scripts on Nervos CKB.

Traditionally, CKB Scripts are primarily used as transaction verifiers. They enforce validation rules and determine whether a transaction is allowed to execute.

However, applications often need additional information about smart contracts, such as token metadata, supported methods, contract behavior, and transaction construction logic.

SSRI addresses this limitation by allowing developers to associate standardized information and callable logic directly with Scripts.

Its main objective is to improve interoperability between smart contracts, decentralized applications, wallets, explorers, and other off-chain infrastructure.

## 2. SSRI Architecture

SSRI consists of two closely related parts:

### 2.1 On-chain Component

On-chain, SSRI establishes standardized behavioral interfaces for CKB Scripts.

Developers can implement methods through Rust traits to describe the functionality supported by a Script.

Examples include:
- Token metadata.
- Balance queries.
- Token transfers.
- Minting operations.
- Contract-specific functionality.

These interfaces help applications identify and interact with different contracts consistently.

### 2.2 Off-chain Component

Off-chain, SSRI allows Scripts to execute inside CKB-VM and return information to external applications.

This enables applications to:
- Discover supported methods.
- Retrieve contract information.
- Read relevant on-chain data.
- Calculate outputs.
- Construct or assist in generating transactions.

Off-chain SSRI execution is separate from normal on-chain transaction verification.

## 3. Core Components

| Component | Responsibility |
|---|---|
| CKB Script | Implements contract behavior and transaction validation |
| SSRI Protocol | Defines standardized methods and execution conventions |
| SSRI SDK | Provides traits, utilities and procedural macros |
| CKB-VM | Executes Script code |
| SSRI Server | Provides an interface for off-chain Script invocation |
| Off-chain Application | Requests information and interacts with contracts |

### 3.1 Architecture Diagram

```mermaid
flowchart TB
    APP["Off-chain Application<br/>dApp / Wallet / Explorer"]
    SERVER["SSRI Server<br/>JSON-RPC Interface"]
    SDK["SSRI SDK<br/>Traits / Utilities / Macros"]
    SCRIPT["SSRI-compliant CKB Script"]
    VM["CKB-VM"]
    CHAIN["CKB Blockchain<br/>Cells / Transactions / Cell Deps"]

    APP -->|"JSON-RPC request"| SERVER
    SERVER -->|"Script execution request"| VM
    VM --> SCRIPT
    SCRIPT --> SDK
    SCRIPT <-->|"Off-chain data access"| CHAIN

    SCRIPT -->|"Method result"| VM
    VM --> SERVER
    SERVER -->|"JSON-RPC response"| APP

    SCRIPT -->|"On-chain verification"| CHAIN
```

**Note:** The diagram illustrates the conceptual relationship between components. The SDK is a development library used when implementing Scripts; it is not a separate runtime service.

## 4. SSRI Execution Flow

A typical off-chain invocation follows this conceptual sequence:

1. An application identifies a CKB Script.
2. The application selects an SSRI method.
3. The method signature is converted into a method path.
4. The application sends the execution request to an SSRI Server.
5. The server invokes the Script through CKB-VM.
6. The Script dispatches the requested method.
7. The method executes and returns its result.
8. The server returns the result to the application.

For transaction-related methods, the returned transaction may require additional inputs, cell dependencies, or completion before submission.

## 5. On-chain vs Off-chain Responsibilities

| Aspect | On-chain | Off-chain |
|---|---|---|
| Execution | Transaction verification | Information and method execution |
| Environment | CKB transaction context | CKB-VM off-chain context |
| Main purpose | Enforce transaction rules | Expose contract functionality |
| Data access | Transaction inputs, outputs and dependencies | Available off-chain SSRI syscalls |
| Result | Transaction accepted or rejected | Method result or error |
| Examples | Transfer validation, authorization | Metadata query, transaction construction |

**Important:** Off-chain execution does not replace on-chain validation. A transaction must still satisfy the relevant on-chain Script rules before it can be accepted.

## 6. Relationship with the CKB Ecosystem

SSRI provides a standardized interaction layer for the CKB ecosystem.

Potential integrations include:

- **Wallets:** Discover contract capabilities and construct transactions.
- **Block explorers:** Retrieve standardized token information.
- **dApps:** Reuse common contract interfaces.
- **Developers:** Reduce duplicated integration logic across applications.
- **Infrastructure:** Support more predictable interaction with different CKB Scripts.

## 7. Practical Learning Targets

The following components will be investigated during this learning program:

| Resource | Learning objective |
|---|---|
| ckb-ssri-std | Understand SSRI SDK implementation |
| ssri-test | Study the first SSRI prototype |
| ssri-server | Understand off-chain method invocation |
| Pausable UDT | Study a practical SSRI-compliant contract |
| Audit report | Understand security considerations |

## 8. References

1. SSRI Introduction: https://talk.nervos.org/t/en-cn-script-sourced-rich-information-script/8256/2
2. SSRI SDK: https://crates.io/crates/ckb-ssri-std
3. SDK Documentation: https://docs.rs/ckb-ssri-std/0.0.1/ckb_ssri_std/
4. SSRI Prototype: https://github.com/Hanssen0/ssri-test
5. SSRI Server: https://github.com/ckb-devrel/ssri-server
6. Pausable UDT: https://github.com/Alive24/pausable-udt

---

**Document purpose:** Provide a high-level understanding of SSRI architecture before investigating protocol details and implementing SSRI-compliant smart contracts.