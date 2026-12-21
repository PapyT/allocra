# Allocra public testnet deployment

Published 21 December 2026 via Vercel (papyt, Sentara Health).
- Public URL: https://allocra-nine.vercel.app
- Directory: https://allocra-nine.vercel.app/#directory
- Production hosting deployment: dpl_4pYBjnaJ3zEmrUokhtC4umJVrTmM (READY)
- Vercel project: prj_RtcgXt2tsg3KeZDAAuC9FUkJ4Kte
- Build: npm ci; npm run build && node build-static.cjs; dist; Node 24.x.
- Scope: only nine frontend source/build files; no wallet secrets, signers, test runner, or lab configuration uploaded.
- Browser QA: live directory returned 5 vaults, 2 settled invoices (10 and 1 test XLM), 0 open invoices; original 10 XLM invoice deep-linked with three settled allocations (5/3/2 XLM), ledger 6362152; no browser console errors observed.
- Router: CBDM2YZLBUKWVBIBT655TB2FB3ZAVN4MT6YP5MI4QAXMOC6UPYMKX6SF.
- Original transaction: https://stellar.expert/explorer/testnet/tx/a045f7c353e6ae3bb584f013855f9d3b7f6d1984c459347f4e79b2985a330fb9
- Permanent deployment public account unchanged: GC4ZGLOS44GEN2KS3XMBOP7DMK6VYNKUPBWGXGF53ETQK4D37YSNUVW7.
- Testnet only. Public-origin connection and disconnect verified with the permanent Testnet wallet; transaction signing still needs validation. Independent security audit and durable full-history indexer pending. The original deployment reported two moderate advisories. The subsequent readiness pass migrates to @stellar/varial-sdk and overrides semver to its patched release; see DRIPS_READINESS.md for fresh validation.
- Source is published at https://github.com/PapyT/allocra; Vercel is deployed directly from reviewed source files, without Git auto-deploy.
