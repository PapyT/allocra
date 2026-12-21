# Stellar Drips Wave readiness

Prepared 21 December 2026. Repository: https://github.com/PapyT/allocra
Demo: https://allocra-nine.vercel.app

## What reviewers can inspect
- Apache 2.0 licensed Soroban router/vault contracts and browser workspace.
- Two independently inspectable Testnet settlements, including a 10 XLM three-vault payment.
- Public evidence, threat model, documented limitations and contributor onboarding.
- Four concrete contributor issues: https://github.com/PapyT/allocra/issues
- CI with read-only permissions: offline frontend tests, dependency audit, static build, compiled-WASM build and Rust host integration tests.

## Fresh readiness checks
- Wallet integration migrated to @stellar/varial-sdk 7.0.0.
- An npm override pins semver 7.8.6 because the SDK pins the vulnerable 7.8.4 release.
- npm audit reports zero vulnerabilities for the installed lockfile. This is an advisory database result, not an independent audit.
- Wallet API compatibility check and static frontend build pass.
- Offline discovery tests pass. npm run test:live separately passes real RPC reads, serialization, approval eligibility, five discovered vaults, two settled invoices and the original transaction receipt.
- Public-origin wallet connection and disconnect verified against the permanent account on Testnet, with no console errors. Browser transaction signing remains pending; SDK/CLI signed-test evidence is not presented as extension signing evidence.
- GitHub CI passed on code commit 458cf9b323ca747939db674cfaa7093b1c44e371: frontend checks, audit and build; both Stellar CLI contract builds; Rust integration tests. Evidence: https://github.com/PapyT/allocra/actions/runs/50756405677

## Application draft
Allocra is a Stellar-native shared-payment coordinator for independent treasury owners and vendors. Each treasury holds its funds in an owner-controlled policy vault. A vendor commits to an exact invoice and contribution breakdown; owners approve their individual shares. A relay settles every contribution atomically, reducing the possibility of partial invoice payment without requiring pooled custody.

The Testnet prototype has a public application, verified multi-vault settlements and adversarial validation evidence. Proposed community work focuses on RPC resilience, accessible field-level validation, storage lifetime/restoration guidance and usable invoice identifiers. These are scoped in public issues with observable acceptance criteria.

This prototype has not undergone independent security review or real user validation. We do not claim production readiness, market adoption, program approval or guaranteed contributor rewards.

## Remaining onboarding
The credential used for publication returned no GitHub organization memberships. Confirm the intended organization before transferring this repository or creating an organization. Drips' documented maintainer workflow requires organization onboarding, GitHub App installation, syncing public repositories and explicit application to the Stellar program.

The maintainer must review and accept the current program terms, verify eligibility and submit truthful application details. No Drips application has been submitted by this preparation pass.

Official guide: https://docs.drips.network/wave/maintainers/participating-in-a-wave/
