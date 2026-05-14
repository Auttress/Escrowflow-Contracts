# Contributing to EscrowFlow Contracts

Thank you for contributing to the EscrowFlow smart contract repository.

## How to contribute

1. Fork the repository.
2. Create a feature branch: `git checkout -b feature/<name>`.
3. Add tests for new contract logic.
4. Run `cargo fmt --all` and `cargo test --workspace`.
5. Submit a pull request against `main` with a clear description.

## Code quality

- Keep contract functions small and explicit.
- Add comments for any business logic or authorization checks.
- Prefer on-chain state model clarity over complex abstractions.

## Issue reporting

If you find a bug or have a feature request, open an issue with:
- Summary of the problem
- Expected behavior
- Steps to reproduce or design rationale
