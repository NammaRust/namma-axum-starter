# Contributing

Thank you for your interest in contributing to `namma-axum-starter`.

This project is designed for beginners and intermediate Rust developers who want to learn Rust backend development through a real open-source project. You do not need to be an expert to help.

## Welcome

Namma Axum Starter grows step by step. We value readable code, clear documentation, patient review, and small improvements that make the project easier to learn from.

If this is your first open-source contribution, you are welcome here.

## Who Can Contribute

You can contribute if you are:

- New to Rust and want to improve docs or examples
- Learning Axum and want to add small route improvements
- Comfortable with Rust and want to add tests or cleanup
- Interested in writing beginner-friendly explanations
- Reviewing issues and pull requests
- Helping maintain a welcoming community

## Contribution Types

Useful contributions include:

- Docs: README improvements, guides, explanations, examples
- Code: small route examples, refactors, response helpers
- Tests: route tests, integration tests, test helpers
- Examples: sample requests, curl commands, config examples
- Issues: bug reports, feature suggestions, beginner task ideas
- Reviews: pull request feedback, typo checks, design discussion

## Before You Start

- Read the [README.md](README.md).
- Check the [ROADMAP.md](ROADMAP.md).
- Look for open issues before starting larger work.
- Keep changes small and focused.
- Ask first before adding large features.

Please do not add database, JWT, Docker, or CI changes in Phase 1 unless maintainers have already opened or approved an issue for that work.

## Fork And Clone

Fork the repository on GitHub, then clone your fork:

```bash
git clone https://github.com/YOUR_USERNAME/namma-axum-starter.git
cd namma-axum-starter
```

Add the original repository as `upstream`:

```bash
git remote add upstream https://github.com/NammaRust/namma-axum-starter.git
```

## Setup Project Locally

Create a local environment file:

```bash
cp .env.example .env
```

Run the project:

```bash
cargo run
```

Check the health route:

```bash
curl http://127.0.0.1:3000/health
```

Run formatting and compile checks:

```bash
cargo fmt --check
cargo check
```

## Branch Naming Guide

Create a branch for your change:

```bash
git checkout -b docs/improve-readme
```

Good branch name examples:

```text
docs/update-readme
feat/add-health-test
fix/config-port-parse
chore/update-roadmap
```

Use a short name that describes the work.

## Commit Message Guide

Use conventional commit prefixes where possible:

```text
feat: add health route test
fix: handle invalid port config
docs: improve local setup steps
test: add users route test
refactor: simplify response helper
chore: update roadmap wording
```

Common prefixes:

- `feat:` for a new feature
- `fix:` for a bug fix
- `docs:` for documentation changes
- `test:` for tests
- `refactor:` for code changes that do not change behavior
- `chore:` for maintenance work

Try to keep each commit focused on one topic.

## Pull Request Checklist

Before opening a pull request:

- Run `cargo fmt --check`
- Run `cargo check`
- Keep the change focused
- Update docs if behavior changed
- Explain what changed
- Explain why the change is useful
- Mention how you tested it
- Link the related issue if one exists

## How To Make A Pull Request

1. Make your change.
2. Run `cargo fmt --check`.
3. Run `cargo check`.
4. Commit your work.
5. Push your branch.
6. Open a pull request on GitHub.

## Good First Issue Guidance

Good first issues should be small, clear, and useful for learning.

Examples:

- Improve README wording
- Add route documentation
- Add a test for `GET /health`
- Add comments that help beginners understand code
- Improve error response examples
- Add middleware explanation
- Add curl examples
- Add environment variable docs
- Add a beginner-friendly issue template

If you are creating a good first issue, include:

- What file to look at
- What needs to change
- How to test the change
- Any helpful links or examples

## Code Style

- Keep code simple and readable.
- Prefer clear names over clever names.
- Keep functions small when possible.
- Avoid unnecessary abstractions.
- Add comments only when they help a beginner understand the code.
- Avoid adding new dependencies unless they are needed and discussed.

## Rust Style

- Run `cargo fmt` before committing.
- Run `cargo check` before opening a pull request.
- Prefer explicit, readable error handling.
- Use existing project patterns before adding new ones.
- Keep modules focused.
- Do not introduce advanced patterns just to make code look more complex.

## Testing Checklist

For Phase 1, tests are still planned. When tests are added, contributors should run:

```bash
cargo test
```

Until then, use:

```bash
cargo fmt --check
cargo check
cargo run
```

Then manually check:

```bash
curl http://127.0.0.1:3000/health
curl http://127.0.0.1:3000/api/users
```

## How To Ask For Help

If you are unsure, ask in the issue or pull request.

Good questions include:

- "Is this change small enough for this issue?"
- "Which file should I start with?"
- "Should this be docs-only or code too?"
- "How should I test this route?"

Clear questions help maintainers review faster.

## What Not To Do

- Do not add big features without discussion.
- Do not add unnecessary dependencies.
- Do not rewrite the project structure without issue discussion.
- Do not add database code before the planned phase.
- Do not add JWT authentication before the planned phase.
- Do not make beginner examples harder to understand.

## Maintainer Review Process

Maintainers will review pull requests for:

- Correctness
- Simplicity
- Readability
- Beginner friendliness
- Consistency with the roadmap
- Whether the change was tested

Reviews may ask for changes. That is normal in open source. The goal is to improve the project together.

## Beginner Contributor Tips

- Start with documentation or tests.
- Read the smallest route first: `src/routes/health.rs`.
- Make one change per pull request.
- Run checks before asking for review.
- Ask questions early.
- Do not worry about knowing everything before contributing.

## Quick Command Reference

```bash
cp .env.example .env
cargo run
cargo fmt --check
cargo check
```
