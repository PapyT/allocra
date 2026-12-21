# Allocra testnet deployment receipt (2026-12-20)

Status: CONFIRMED. The permanent user-controlled MeStellar account was imported privately into official Varial by the user. Varial signed the exact testnet envelopes after explicit user approval. The local signer checked the source address, hash equality and Ed25519 signature before submission. No private key was collected; no disposable deployment signer or mainnet funds were used. No prize-payment address has been submitted to the hackathon.

Machine-readable deployment metadata: [deployments/testnet.json](../deployments/testnet.json).

- Router contract: CBDM2YZLBUKWVBIBT655TB2FB3ZAVN4MT6YP5MI4QAXMOC6UPYMKX6SF
- Permanent deployer: GC4ZGLOS44GEN2KS3XMBOP7DMK6VYNKUPBWGXGF53ETQK4D37YSNUVW7
- Native XLM SAC: CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC
- Router WASM SHA-256: 889138485dc592aed2028e8bab7f8c90f96ffe751a25d3dcb7be7383a7b34e39
- Vault WASM SHA-256: b20a78e6dcbb19b7829bf0c96533013830d2ee1e6da07b1ee01bc5b08b7f5ae2

| Operation | Confirmed transaction | Ledger | Fee (stroops) |
|---|---|---|---:|
| vault_upload | [ee08ea7bd875f1320b49f8947c22b84609b4e8b89d5ca82e6d637ec58171ca0a](https://stellar.expert/explorer/testnet/tx/ee08ea7bd875f1320b49f8947c22b84609b4e8b89d5ca82e6d637ec58171ca0a) | 6353543 | 48712692 |
| router_upload | [7f6f18e61c66dc4a5ff7a9cd4e2d4130288b4883618f8fedb322ab9568f4a05f](https://stellar.expert/explorer/testnet/tx/7f6f18e61c66dc4a5ff7a9cd4e2d4130288b4883618f8fedb322ab9568f4a05f) | 6353671 | 74415126 |
| router_deploy | [0943e495e898a53d6065f11735753ae3d302b768968a43960dffb240c8cc45f1](https://stellar.expert/explorer/testnet/tx/0943e495e898a53d6065f11735753ae3d302b768968a43960dffb240c8cc45f1) | 6353793 | 206085 |
Total fees: 123333903 stroops = 12.3333903 test XLM. Testnet balance after deployment: 9987.6666097 XLM. Initial Friendbot activation: 61a65a3ba422ad9f00df41a4bf3937e80ba0bc49545230daa62182fbbb77d658.

## Independent post-deployment checks

- Horizon and RPC confirmed each transaction SUCCESS with the designated source account.
- Router contract executable and stored vault code fetched directly from testnet, hashed, and matched the optimized local artifacts byte-for-byte by SHA-256.
- Read-only asset() invocation returned the expected canonical XLM SAC.
- Factory create_vault(owner=deployer,vendor=deployer,nonce=1,category=1,cap=100000000) passed RPC simulation with a VaultCreated event. This was a non-broadcast smoke test using one actor; no vault was actually created and no funds moved. It validates constructor wiring and factory path, not independent payer settlement.
- 11 local WASM integration tests passed. The subsequent public 3-vault settlement and missing-approval/replay rejection evidence are recorded in TESTNET_DEMO.md and deployments/testnet-demo.json.
- Testnet only. Storage TTL, fee and restoration workflow, signing UX, independent security review, and frontend validation remain release gates.

## Signer workaround and reproducibility

MeStellar 1.0.0's specific origin allowlist does not include lab.stellar.org. Official Lab simulation succeeded but auto-assembly failed. We used locally assembled XDR and a loopback-only Varial signer on PAPY-T. The signer verified exact transaction hashes and source signatures; simulation and submission used the official Stellar testnet RPC and CLI. Uploads already exist; don't blindly redeploy. Signed envelopes and fetched WASM copies live in gitignored logs/deployment.

Use a separate controlled account for test participants; never treat a testnet contract address as a mainnet payment destination. Stellar testnet can reset; verify deployment remains valid before submission or demo.
