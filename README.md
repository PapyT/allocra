# Allocra

Independent treasuries. One shared payment.

[Live application](https://allocra-nine.vercel.app) · [Public directory](https://allocra-nine.vercel.app/#directory) · [Testnet evidence](docs/TESTNET_DEMO.md)

Allocra coordinates shared vendor payments on Stellar Soroban without pooling treasury custody. A vendor publishes an invoice with exact contributions from 2–5 registered vaults. Each treasury owner approves their share against its spending policy. A relay settles all contributions in one transaction, or the transaction rolls back.

## Try it

Open the [public directory](https://allocra-nine.vercel.app/#directory), search for an invoice and select **Inspect invoice**. No wallet is required to read records. The overview also links to a completed three-treasury example.

The verified example pays **10 test XLM**, split **5 + 3 + 2 XLM**:
[View settlement transaction](https://stellar.expert/explorer/testnet/tx/a045f7c353e6ae3bb584f013855f9d3b7f6d1984c459347f4e79b2985a330fb9).

The application supports invoice publication, vault creation and deposits, spending policies, contribution approvals/revocation, settlement and read-only discovery. Signing requires a compatible Varial/Freighter extension on Stellar Testnet.

## Status and limitations

- Public frontend and Soroban contracts deployed to Stellar Testnet.
- Two confirmed settlement cases; public deployment and evidence are in [deployments/](deployments/) and [docs/](docs/).
- Eleven Rust integration tests previously passed against contract WASMs; frontend checks cover validation and discovery.
- Public-domain wallet signing, user validation, independent security review and a durable full-history indexer remain pending.
- Wallet adapter migrated to @stellar/varial-sdk 7.0.0; patched semver 7.8.6 is enforced through an npm override. The current audit result is recorded in docs/DRIPS_READINESS.md.
- Prototype for test funds only. Approval is revocable and does not reserve a balance; withdrawal or policy changes may prevent settlement.
- RPC event retention can limit discovery. Known invoice and vault identifiers can still be inspected directly.

## Repository

| Path | Purpose |
| --- | --- |
| contracts/router | Invoice registry, vault factory and atomic settlement |
| contracts/vault | Owner-controlled contribution custody and policy |
| tests | Soroban WASM integration tests |
| web | Browser workspace, SDK helpers and frontend tests |
| deployments | Public Testnet addresses and transaction evidence |
| docs | Design, threat model, validation and deployment notes |
| scripts | Original PAPY-T environment utilities |

## Run the frontend

Requires Node.js and npm (the hosted build uses Node 24).

```sh
git clone https://github.com/PapyT/allocra.git
cd allocra/web
npm ci
npm run build
npm test
npm start
```

The default npm test runs deterministic checks without the network; npm run test:live separately verifies the recorded Testnet cases and requires live RPC/Horizon access. CI runs offline checks, an audit and static build, plus a separate compiled-WASM Rust test job. Open http://localhost:4173. To produce static hosting output, run `npm run build:static`; serve `web/dist`. No backend or wallet secret is required.

## Build contracts

Install Rust, the `wasm32v1-none` target, and Stellar CLI compatible with Soroban SDK 30.0.0 (original deployment used CLI 30.1.0). From the repository root:

```sh
rustup target add wasm32v1-none
mkdir -p artifacts
stellar contract build --package allocra-vault --locked
stellar contract build --package allocra-router --locked
cp target/wasm32v1-none/release/allocra_vault.wasm artifacts/vault.wasm
cp target/wasm32v1-none/release/allocra_router.wasm artifacts/router.wasm
cargo test --locked -p allocra-integration
```

Tests embed these WASMs from `artifacts/`. The existing `scripts/*-local.sh` wrappers use PAPY-T's installed toolchain/cache and are not portable setup scripts. Deployment/lab runners also require their original local configuration; do not run them as generic onboarding commands.

## Testnet deployment

Router: `CBDM2YZLBUKWVBIBT655TB2FB3ZAVN4MT6YP5MI4QAXMOC6UPYMKX6SF`

The permanent user-controlled account signed the contract deployment. Frontend hosting does not require a blockchain signer. Public configuration contains addresses and transaction hashes, never private keys.

See [deployment receipt](docs/TESTNET_DEPLOYMENT.md), [settlement evidence](docs/TESTNET_DEMO.md) and [public hosting record](docs/PUBLIC_DEPLOYMENT.md).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [threat model](docs/THREAT_MODEL.md). Please keep changes focused and document the behavior, validation and remaining limitations. Participation in Drips requires separate program approval; publishing this repository does not establish acceptance or rewards.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).

