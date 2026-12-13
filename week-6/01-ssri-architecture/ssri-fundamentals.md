# SSRI Fundamentals — Protocol and Technical Concepts

**Project:** CKB Learning Program  
**Topic:** Script-Sourced Rich Information (SSRI)  
**Subject:** Protocol Fundamentals and Technical Research  
**Status:** Research and Study

---

## 1. What is SSRI?

SSRI stands for Script-Sourced Rich Information.

It is a protocol designed to strongly bind relevant information, conventions, and executable logic to CKB Scripts.

In the traditional CKB development model, Scripts primarily act as transaction verifiers. They enforce the rules governing cell state transitions.

However, this approach does not provide a standardized way for external applications to discover contract functionality or retrieve information directly from Scripts.

SSRI extends Script capabilities by defining:
- Standardized behavioral interfaces.
- Method identification and dispatch.
- Off-chain Script execution.
- Standardized data encoding.
- Access to relevant blockchain information.

The objective is to improve interoperability and reduce duplicated contract-specific logic across applications.

## 2. Problems SSRI Solves

### 2.1 Lack of Standardized Contract Information

Different UDT implementations may expose token information in different ways.

Applications need predictable interfaces to retrieve:
- Token name.
- Token symbol.
- Decimal precision.
- Balance information.
- Supported contract functionality.

### 2.2 Duplicated Transaction Construction Logic

Without standardized interfaces, different applications may independently implement transaction construction logic for the same contract.

This creates duplicated development work and increases integration complexity.

### 2.3 Limited Contract Discoverability

Applications need a reliable way to discover what methods a Script supports.

SSRI introduces method discovery and standardized behavioral interfaces to address this problem.

## 3. SSRI Design

SSRI consists of two main design aspects.

### 3.1 On-chain Behavioral Standard

SSRI uses standardized method definitions, conceptually similar to Rust traits.

A Script can implement a set of methods representing its supported behavior.

For example, a UDT may implement methods related to:
- Token metadata.
- Balance queries.
- Transfer operations.
- Minting operations.

### 3.2 Off-chain Execution Standard

SSRI defines conventions for executing Scripts outside normal transaction verification.

Off-chain execution still uses CKB-VM.

It provides access to specific information and syscalls that help Scripts interact with relevant blockchain data.

## 4. Method Paths

### 4.1 Definition

A method path is a 64-bit identifier (8 bytes) used to identify an SSRI method.

According to the SSRI specification, the method path is derived from the first 8 bytes of the CKB hash of the method signature.

### 4.2 Method Signature Format

The general format is:

`[<trait>.]<method>`

Examples:

```text
calc_unlock_time
UDT.symbol
UDT.name
SSRI.version
SSRI.get_methods
```

A trait prefix is recommended for common abstract behavior methods to reduce naming conflicts.

### 4.3 Method Path Generation

Conceptually:

```text
Method Signature
       |
       v
CKB Hash
       |
       v
First 8 Bytes
       |
       v
64-bit Method Path
```

For example:

```text
SSRI.get_methods
       |
       v
CKB Hash
       |
       v
First 8 Bytes
       |
       v
0x58f02409de9de7b1
```

The SSRI Server repository provides this example method-path value.

When passing the method path to the Script, its byte representation must follow the protocol's expected encoding. The server example encodes the method path as little-endian bytes.

### 4.4 Method Dispatch

An SSRI-compliant Script reads its method path from `argv[0]`.

The remaining arguments are passed to the corresponding method.

Conceptually:

```text
CKB-VM Program Entry
        |
        v
Read argv[0]
        |
        v
Identify Method Path
        |
        v
Dispatch Requested Method
        |
        v
Execute Method
        |
        v
Return Result
```

The original verifier behavior can be executed when no method path is supplied.

An invalid method path length or unsupported method should result in an error.

### 4.5 Method Overloading

SSRI method paths do not include method type parameters.

Therefore, methods cannot be distinguished by parameter types alone.

Method overloading is not supported under this method identification scheme.

## 5. Standard SSRI Methods

SSRI defines several general methods to improve Script discoverability and interoperability.

### 5.1 SSRI.version

Signature:

```rust
fn version() -> u8;
```

Purpose:

Returns the SSRI protocol version implemented by the Script.

The introduction specifies that this method should currently return `0`.

### 5.2 SSRI.get_methods

Signature:

```rust
fn get_methods(offset: u64, limit: u64) -> Vec<Bytes8>;
```

Purpose:

Enumerates the method paths supported by a Script.

Parameters:

- `offset`: Starting position in the method list.
- `limit`: Maximum number of methods to return.
- `limit = 0`: No result limit.

This method allows applications to discover the Script's supported functionality.

### 5.3 SSRI.has_methods

Signature:

```rust
fn has_methods(methods: Vec<Bytes8>) -> Vec<bool>;
```

Purpose:

Checks whether specified method paths are supported by the Script.

It returns a boolean result for each requested method.

### 5.4 SSRI.get_cell_deps

Signature:

```rust
fn get_cell_deps(offset: u64, limit: u64) -> Vec<CellDep>;
```

Purpose:

Enumerates the cell dependencies required by the Script during on-chain execution, excluding the Script itself.

It supports pagination through `offset` and `limit`.

## 6. Off-chain Execution Environment

Off-chain Scripts still execute inside CKB-VM.

The SSRI introduction describes four execution levels:

| Level | Description |
|---|---|
| Code | Access to program code |
| Script | Access to the complete Script structure |
| Cell | Access to a complete cell structure |
| Transaction | Access to transaction structure |

These levels determine which information is available during execution.

### 6.1 Relevant Off-chain Syscalls

The SSRI introduction describes several syscalls for retrieving information.

| Syscall | Purpose |
|---|---|
| `ckb_find_out_point_by_type` | Finds a live cell using its type Script |
| `ckb_find_cell_by_out_point` | Retrieves a cell using its out point |
| `ckb_find_cell_data_by_out_point` | Retrieves cell data using its out point |

These syscalls enable off-chain Script execution to obtain additional blockchain information.

Their availability and behavior depend on the execution environment.

## 7. Data Encoding and Serialization

SSRI defines conventions for method parameters and return values.

| Data type | Encoding |
|---|---|
| Numeric types | Little-endian |
| Boolean | One byte; zero is false, non-zero is true |
| String | UTF-8 encoded bytes stored as a Molecule `vector<byte>` |
| Composite types | Molecule encoding |

Consistent encoding is essential because both the Script and its off-chain caller must interpret method parameters and return values correctly.

## 8. SSRI SDK

The `ckb-ssri-std` crate provides utilities for implementing SSRI-compliant smart contracts.

Its documented features include:

### 8.1 Public Traits

Predefined interfaces that developers can implement to expose standardized contract functionality.

### 8.2 Utility Functions

Helper functions for:
- SSRI-VM syscalls.
- Method handling.
- Data processing.

### 8.3 Procedural Macros

Macros that simplify SSRI method implementation and generation.

### 8.4 No Standard Library

The SDK is designed for the constrained smart contract environment and supports no_std development.

## 9. Practical Example: UDT

A User-Defined Token can expose standardized functionality through an SSRI-compatible interface.

Examples include:

| Method | Purpose |
|---|---|
| `UDT.name` | Retrieve token name |
| `UDT.symbol` | Retrieve token symbol |
| `UDT.decimals` | Retrieve decimal precision |
| `UDT.balance` | Query token balance |
| `UDT.transfer` | Construct a transfer transaction |
| `UDT.mint` | Construct a mint transaction |
| `UDT.verify_transfer` | Verify transfer behavior |

These methods are examples from the UDT public module interface. A Script must implement the corresponding interface to expose the functionality.

## 10. Security Considerations

SSRI introduces additional ways for applications to interact with Scripts.

Important considerations include:

1. Off-chain method execution must not be confused with transaction authorization.
2. Critical transaction rules must still be enforced by on-chain validation.
3. Method arguments and return values must use consistent serialization.
4. Unsupported methods should be handled safely.
5. Transaction construction results must be completed and validated before submission.
6. Developers must carefully verify cell dependencies and transaction context.

## 11. Relationship Between SSRI and Traditional CKB Scripts

| Traditional CKB Script | SSRI-compliant Script |
|---|---|
| Primarily transaction verification | Transaction verification plus standardized methods |
| Limited standardized discoverability | Method discovery |
| Contract-specific integration | Reusable interfaces |
| External logic often duplicated | Logic can be associated with Script methods |
| Transaction validation | Transaction validation and off-chain information access |

SSRI extends the interaction model without removing the underlying CKB Script validation mechanism.

## 12. Research Conclusions

SSRI provides a standardized way to expose information and functionality from CKB Scripts.

Its most important contributions are:

- Stronger binding between contract behavior and information.
- Standardized method identification.
- Off-chain Script execution through CKB-VM.
- Reusable public module interfaces.
- Improved interoperability between applications and smart contracts.

Understanding these fundamentals provides the foundation for studying the SSRI SDK, SSRI Server, and practical SSRI-compliant contracts such as Pausable UDT.

## 13. References

1. SSRI Protocol Introduction: https://talk.nervos.org/t/en-cn-script-sourced-rich-information-script/8256/2
2. SSRI SDK: https://crates.io/crates/ckb-ssri-std
3. SDK Documentation: https://docs.rs/ckb-ssri-std/0.0.1/ckb_ssri_std/
4. SSRI Server: https://github.com/ckb-devrel/ssri-server
5. SSRI Prototype: https://github.com/Hanssen0/ssri-test
6. Pausable UDT: https://github.com/Alive24/pausable-udt

---

**Document purpose:** Establish the technical foundation required to inspect, implement, and validate SSRI-compliant smart contracts on Nervos CKB.