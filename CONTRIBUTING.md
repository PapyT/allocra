# Contributing to Allocra

Start with the README, contracts and docs/THREAT_MODEL.md. Use Testnet and test assets only.

## Useful contribution areas

- Validate browser wallet connection and transaction signing on the public origin.
- Investigate the reported dependency advisories and migrate the wallet adapter with compatibility checks.
- Improve RPC discovery resilience and provide a durable event index.
- Improve accessible form feedback and participant onboarding.
- Expand documented integration coverage where it protects a concrete contract invariant.

Discuss substantial changes in a GitHub issue before implementation. Describe the user problem, scope, acceptance criteria and validation needed. Work on a feature branch and submit a focused pull request explaining the behavior and relevant checks.

Never commit wallet identities, seed phrases, secret keys, tokens, environment files, signed transaction logs or local lab configuration. The deployment and participant accounts serve different roles. Do not replace the permanent deployment account.

The original local testnet transaction runners require private external configuration and may submit transactions. Do not run them as ordinary tests.

Drips issues must be approved and assigned through the program's workflow before work is treated as eligible. No contribution carries a promise of payment.
