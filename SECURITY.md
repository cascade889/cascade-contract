# Security

## Reporting

Report vulnerabilities privately through GitHub's "Report a vulnerability" button on this repository's Security tab.
Do not open a public issue.

## Scope

- The contract holds the funded token balance of every plan until each recipient claims. Funds can only move to the
  recipient stored in the plan, in the stored amount, once.
- There is no admin, no upgrade entry point and no cancellation in this release.
- It settles in one SEP-41 token fixed at deployment. Tokens that charge a fee on transfer are rejected at `fund`.
- Not audited. Use testnet and local networks only until it has been reviewed.
