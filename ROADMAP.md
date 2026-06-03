# Roadmap

This roadmap is designed to grow the project slowly from a simple Axum starter into a production-inspired backend learning project.

## Phase 1: Starter Foundation

### Goal

Build a small working Axum backend with clean structure.

### Why It Matters

Beginners need a working project that is easy to read before learning advanced backend features. Phase 1 creates the foundation: server startup, routing, config, logging, middleware, and basic response patterns.

### Tasks

- Project setup
- Axum server
- Tokio runtime
- Health route
- Demo users route
- Config loading
- Tracing logs
- CORS middleware
- Basic response pattern
- Basic error pattern
- README and docs

### Beginner-Friendly Issues

- Improve README wording
- Add curl examples to route docs
- Add comments to explain simple route handlers
- Document environment variables more clearly
- Add a small explanation of `AppState`

### Intermediate Issues

- Add basic route tests
- Improve error response examples
- Add a small middleware explanation
- Add a lightweight architecture note

### Expected Outcome

The repository has a clean, working Axum server that new contributors can run locally and understand without needing database or authentication knowledge.

## Phase 2: Beginner Developer Experience

### Goal

Make the project easier to understand, test, and contribute to.

### Why It Matters

Once the starter runs, contributors need examples and guardrails. Tests, validation examples, templates, and beginner docs make the project easier to extend safely.

### Tasks

- Add route tests
- Add integration tests
- Request validation
- Better response helpers
- Middleware examples
- Examples folder
- Issue templates
- PR template
- Beginner docs

### Beginner-Friendly Issues

- Add a test for `GET /health`
- Add a test for `GET /api/users`
- Write docs explaining `cargo fmt` and `cargo check`
- Create good first issue templates
- Add examples for successful and error responses

### Intermediate Issues

- Add a reusable test helper
- Add validation examples for JSON payloads
- Improve middleware organization
- Add a small guide for writing Axum handlers

### Expected Outcome

The project becomes easier to test, review, and contribute to. New contributors have clearer places to start.

## Phase 3: Real Backend Features

### Goal

Introduce common backend features used in real projects.

### Why It Matters

Most backend projects need users, authentication, validation, password hashing, and persistence. Phase 3 introduces these features after the foundation and developer experience are in place.

### Tasks

- User module
- DTOs
- Request validation
- Authentication with JWT
- Password hashing with argon2
- PostgreSQL setup
- SQLx integration
- Migrations
- Auth routes
- Protected routes

### Beginner-Friendly Issues

- Document what a DTO is
- Add examples for request and response bodies
- Write docs explaining migrations
- Add route documentation for auth endpoints
- Improve setup notes for PostgreSQL

### Intermediate Issues

- Add SQLx models and queries
- Add password hashing utilities
- Add JWT token creation and validation
- Add protected route examples
- Add integration tests with a test database strategy

### Expected Outcome

The project demonstrates a real backend flow with users, authentication, and PostgreSQL while keeping each module understandable.

## Phase 4: Tooling and Deployment

### Goal

Make the project easier to run, test, and deploy.

### Why It Matters

Good tooling helps contributors avoid local setup problems and gives maintainers confidence when reviewing pull requests.

### Tasks

- Docker support
- Dockerfile
- docker-compose.yml
- PostgreSQL service
- GitHub Actions CI
- `cargo fmt` check
- `cargo clippy` check
- `cargo test`
- API docs
- Deployment guide

### Beginner-Friendly Issues

- Document Docker setup
- Add a troubleshooting section
- Improve CI explanations
- Add API route examples to docs
- Write a deployment glossary

### Intermediate Issues

- Add GitHub Actions workflow
- Add Docker Compose for app and PostgreSQL
- Add clippy checks in CI
- Add deployment guide for a beginner-friendly platform

### Expected Outcome

The project can be checked automatically in CI and run in a more consistent local environment with Docker.

## Phase 5: Production Readiness

### Goal

Add production-inspired features without making the project too hard.

### Why It Matters

Production systems need more than routes and database queries. This phase introduces common operational patterns while keeping them explained and optional.

### Tasks

- Advanced middleware
- Rate limiting
- Role-based authorization
- Request ID middleware
- Error logging
- Config profiles
- Pagination
- Background jobs
- Graceful shutdown
- Security checklist
- Production checklist

### Beginner-Friendly Issues

- Add docs for rate limiting concepts
- Add a security checklist draft
- Add examples for pagination responses
- Explain request IDs in docs
- Improve production checklist wording

### Intermediate Issues

- Add rate limiting middleware
- Add role-based authorization examples
- Add graceful shutdown
- Add structured error logging
- Add pagination helpers

### Expected Outcome

The project teaches production-minded backend patterns without becoming a large production platform.

## Phase 6: Learning Resources

### Goal

Help contributors learn while contributing.

### Why It Matters

A beginner-friendly project should not only provide code. It should also explain why the code is structured the way it is and help contributors build confidence.

### Tasks

- Add module explanations
- Add architecture docs
- Add diagrams
- Add beginner tasks
- Add video/article references later
- Add "How Axum works" guide

### Beginner-Friendly Issues

- Explain one source file in simple language
- Add a glossary for common backend terms
- Add a guide for reading the codebase
- Add beginner task labels
- Add links to useful Rust learning resources

### Intermediate Issues

- Create architecture diagrams
- Write a guide for Axum extractors
- Write a guide for middleware layers
- Add docs for project design decisions
- Curate learning references for each phase

### Expected Outcome

The repository becomes a learning path as well as a code starter.

## Notes

- SQLx and database code are intentionally planned for Phase 3.
- JWT authentication is intentionally planned for Phase 3.
- Docker and GitHub Actions are intentionally planned for Phase 4.
- Phase 1 should stay small, readable, and easy for new contributors to understand.
- Large features should be discussed before implementation.
