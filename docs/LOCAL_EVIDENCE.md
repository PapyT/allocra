# Allocra local contract foundation verification

Date: 2026-12-20. Device: PAPY-T, GrantRooms-Alpine WSL.
Stellar CLI 30.1.0; soroban-sdk = 30.0.0.

## Optimized artifacts
- router.wasm: 11897 bytes; SHA-256 889138485dc592aed2028e8bab7f8c90f96ffe751a25d3dcb7be7383a7b34e39
- vault.wasm: 7713 bytes; SHA-256 b20a78e6dcbb19b7829bf0c96533013830d2ee1e6da07b1ee01bc5b08b7f5ae2

## Test summary

11 passed, 0 failed. Soroban host tests execute the compiled WASMs and selectively mock the exact required account invocations; local mock authorizations do not replace public wallet signing tests. Stellar asset mint is mocked only for fixture funding.

- 3 and 5 factory-origin vaults settle exact amounts
- missing final approval rolls back prior transfers and preserves earlier approvals
- withdrawal after approval causes underfunding, no partial transfers; replenishment permits retry
- expiration, revision, revocation and policy epoch invalidate unsafe settlement
- unauthorized approval, direct payment, withdrawal, publication, vault creation and cancellation rejected
- nonfactory, duplicate, negative and incorrect sum allocations rejected
- settled/cancelled references terminal; vendor-scoped references; factory nonce replay rejected

Local settlement resource estimates (not actual testnet fees):
- Three vaults: 3,164,817 instructions; 2,867,161 memory bytes; 8 written entries; 2,092 event bytes.
- Five vaults: 4,932,628 instructions; 3,245,305 memory bytes; 12 written entries; 3,220 event bytes.

The previous separate lab testnet transaction was d803f0bcb31c5c57ecfede0dbc77ad19675949344444c2cdd6cda1fe1a6f3abb; it does not establish testnet deployment or validation of these new contracts.

Local logs: logs/build.log and logs/test.log. Build currently warns about deprecated deploy_v2 API and host cdylib target; neither prevented the tests. Before release, modernize the API, independently verify and retest resource limits, TTL/storage rent, security and signed testnet deployment.

Historical checkpoint: this file records the December 20 local test run. Subsequent permanent-wallet Testnet deployment, two public settlements, hosted frontend and GitHub publication are documented in TESTNET_DEPLOYMENT.md, TESTNET_DEMO.md and PUBLIC_DEPLOYMENT.md. Drips application remains pending.
