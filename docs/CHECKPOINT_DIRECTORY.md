# Allocra development checkpoint — Dec 21, 2026

## Public testnet adversarial SDK validation
The app's transaction builder, prepare, signer adapter, signed-transaction hash verification, submission and confirmation flow was used with four lab aliases through Stellar CLI. No secret material was extracted, and the permanent deployment account was not used. This is an end-to-end SDK test, NOT a browser-wallet signature test. The original 10 XLM case remained unchanged.

- New vaults: CASKUFFUX6NLJ2YPYQXVUZ7LRKUNI7BML2DLEXZPMZ3LKTH425M6NQL4, CCEBPW3YBJTHILUPDYL4KCAUVTBDKPVLQ4QSYGYR6EIO4RPRFZXFC7VH.
- Invoice reference: d422222222222222222222222222222222222222222222222222222222222222.
- Two owners independently funded 2 test XLM each, then approved 0.4 and 0.6 XLM. An unrelated third actor relayed settlement.
- Settlement: https://stellar.expert/explorer/testnet/tx/b64e24fa00157a0515df4478418c3309c459f2a7856f279591c7ccf20e194ff8.
- Exact balance changes: vault A 2 -> 1.6 XLM; vault B 2 -> 1.4 XLM; vendor +1 XLM.
- Wrong amount (contract #7), missing/revoked approval (#4), stale epoch (#5) each rejected in live RPC simulation with unchanged balances and Open status.
- Unauthorized withdrawal was rejected before requesting signer. Network and account mismatch blocked before transaction preparation.
- Evidence: deployments/testnet-adversarial-sdk.json, including hashes and before/after values. Do not rerun the mutating runner without inspecting checkpoint; it refuses to run if report exists.

## Directory and user experience
- New Directory tab finds public events from the deployed router, re-reads state from source contracts, shows all or connected-wallet relevant records, and supports lookup by address/reference/status.
- Public identifiers may be saved in browser local storage. Live financial state is not cached. Manual address/reference lookup remains available.
- RPC event history is bounded; the directory starts at max(deployment ledger, oldest retained ledger), uses cursor pagination and reports truncation. This is not a durable full-history indexer. A persistent service/database is a future improvement.
- Direct invoice links encode vendor and reference in URL fragment. Mobile navigation wraps all five tabs, no page width overflow at 390px test viewport; table scroll remains confined to its container.
- Approval reason displays missing, expired, wrong amount, stale policy, insufficient balance or policy mismatch. Uses RPC-reported latest ledger close time rather than device clock.
- Signer guard refuses external account authorization, wallet network/account changes, a modified transaction body and estimated fee above 5 test XLM. No real wallet funds or mainnet.
- Build verified locally, smoke and directory tests passed, browser desktop/mobile read-only QA passed (five vaults and two settled invoices discovered). Wallet-specific filtering tested programmatically; actual wallet-extension signature on the workspace origin remains pending.

## Run and deploy
In web/: npm ci; npm run build; npm test; npm start. Browser locally at http://localhost:4173/#directory.
A Vercel static build config is provided. Run npm run build:static to create dist/ with exactly index.html, style.css, bundle.js. No keys, CLI configs, test runner or private workspace artifacts belong in public publish output.
Published frontend: https://allocra-nine.vercel.app. Source: https://github.com/PapyT/allocra. See PUBLIC_DEPLOYMENT.md and DRIPS_READINESS.md for the current status.
