SSRI SERVER RUNTIME VALIDATION
Date: 2026-12-13

Environment:
- CKB RPC: http://127.0.0.1:8114/
- SSRI Server: http://127.0.0.1:9090
- Script debug: disabled

Test:
- JSON-RPC method: run_script_level_code
- Transaction hash: 0x0000000000000000000000000000000000000000000000000000000000000000
- Output index: 0
- Arguments: []

Expected:
- The server should reject the nonexistent cell.

Actual:
- JSON-RPC version: 2.0
- Request ID: 1
- Error code: 1002
- Error message: Cell not found

Result: PASS

Interpretation:
The SSRI Server accepted the HTTP JSON-RPC request,
recognized run_script_level_code, attempted cell retrieval,
and returned a structured error for the missing cell.

Limitation:
This negative test does not prove successful RISC-V execution
or execution of a deployed SSRI contract.
