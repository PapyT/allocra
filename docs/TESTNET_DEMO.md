# Allocra public testnet demonstration

## Deployment identity and scope
- Network: Stellar Testnet only. Native test XLM via the Stellar Asset Contract.
- Permanent deployment account: GC4ZGLOS44GEN2KS3XMBOP7DMK6VYNKUPBWGXGF53ETQK4D37YSNUVW7
- Router: CBDM2YZLBUKWVBIBT655TB2FB3ZAVN4MT6YP5MI4QAXMOC6UPYMKX6SF
- Demonstration actors: three distinct lab treasury owners, one distinct vendor. The permanent deployer did not fund, publish, approve, or relay the demo.
- Public source of truth: deployments/testnet-demo.json (CLI checkpoint and transaction outputs).
- No mainnet testing, real money or signing keys are included.

## Confirmed transactions

| Action | Testnet transaction |
|---|---|
| Create vault A | cac62498e04d3f796761a303d1905d80baea673ff73e514557b6c3a7017af926 |
| Create vault B | a8adf733066ea9bef8c2ae822e5c36dba594a5f43abc56cceef2d9111cf8c36f |
| Create vault C | 04b67fc0a476ac53bc280638e72277789897d8c1d13760e616fbe2958afe241b |
| Fund A | d0d99f1c8d638b26f131be6377183ccc7d60964c96b2c63d7a87d45026e43234 |
| Fund B | 079ac36a05f276e98787bdf94015b7161cc12ecbcfa595c849a7a6ba4b9534c0 |
| Fund C | 90b93f50c762745b8ad8d2b77fb4a0ff39a8a10d5b8ad8872fca01370da65316 |
| Publish invoice | e1c233019207eb2a91c21b51c7b90a15dbb1c58ed09564f8f33d92d7120cb873 |
| Approval A | d1536521d6baba3092a3d0c39c1002889beced3d3ffd96ce36531259846ec2ed |
| Approval B | db555deff95a87ff12d14244321b5080bcb9d3abd758b2088faf9a394aa30cc5 |
| Approval C | f911e0584d496bd925fe1387b71ae520bf7684811fd12967b52b5b8cdc491efe |
| **Atomic settlement** | **a045f7c353e6ae3bb584f013855f9d3b7f6d1984c459347f4e79b2985a330fb9** |

Explorer: https://stellar.expert/explorer/testnet/tx/a045f7c353e6ae3bb584f013855f9d3b7f6d1984c459347f4e79b2985a330fb9

Ledger 6362152; router status Settled. Exact ledger deltas measured in stroops (10,000,000 stroops = 1 XLM).

| Account | Before | After rejection | After settlement | After replay rejection |
|---|---:|---:|---:|---:|
| Vault A | 100000000 | 100000000 | 50000000 | 50000000 |
| Vault B | 100000000 | 100000000 | 70000000 | 70000000 |
| Vault C | 100000000 | 100000000 | 80000000 | 80000000 |
| Vendor | 100098753383 | 100098753383 | 100198753383 | 100198753383 |

A missing third approval caused live RPC simulation to fail with vault contract error 4 (MissingApproval). After approval C was broadcast, the settlement succeeded. A repeat invocation failed live simulation with router contract error 2 (ClosedInvoice). Both rejected scenarios were **simulations**, not failed transactions broadcast to the ledger. Every balance was checked before and after. The successful settlement was broadcast and confirmed.

Funding C was accepted on chain even though the CLI returned a network error; its signing hash was reconciled with a successful Horizon transaction at ledger 6357216. Do not blindly repeat an interrupted mutation. Resolve the transaction hash against Horizon/RPC and checkpoint it first.

## Web workspace
PAPY-T Windows working directory: `%USERPROFILE%\allocra-app`.
Canonical sources in `web/` of the repository. Run from web:

```sh
npm ci
npm run build
npm test
npm start
```

Open http://localhost:4173. The server permits only the three static app files, binds to loopback and has no backend signing endpoint. Open the live test case with no wallet. The browser queries contract state on Stellar Testnet. Vendor, owner, and relay workflows are wired to wallet-mediated transactions; without a wallet write actions are disabled. Wallet private keys are never requested or stored. Wallet connection must be on Testnet, with the selected wallet account checked again before signing. Prepared transaction body hash must match returned signed transaction before submission.

QA performed Dec 21, 2026: esbuild build; exact invoice struct encoding against settled record; 3 vault configurations and balances; Horizon confirmed receipt; amount validation and approval eligibility tests; Chrome read-only live case, treasury inspector, vendor reference generation, 5+3+2 total, disabled unsigned mutations. Browser wallet signature/transaction submission on this new origin and mobile breakpoint QA remain to be exercised. No independent security audit; not a production/mainnet release.

The regression is tied to the current Testnet deployment and observed demo balances. If Stellar resets Testnet or a test participant mutates funds, expected historical balance assertions will fail; redeploy only from the authorized permanent account after explicit instruction. `scripts/validate-testnet.ps1` is the checkpointed local lab runner; it assumes the existing four lab aliases and Windows CLI config. Its hardcoded reference is for this one case, not a reusable production workflow.
