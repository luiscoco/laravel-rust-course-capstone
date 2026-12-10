# Course AI capstone

Lessons 221–300: model requests, document retrieval, checked citations, a bounded catalog agent, queues, workflows, and production exercises. Uses Laravel Rust 0.2.0 and Rust 1.99+.

```sh
python scripts/setup.py
cargo run --locked -- migrate
cargo run --locked
```

Open http://127.0.0.1:8000. Offline labs need no provider credentials. Live requests require configured model credentials and the course access token.

Read [README.txt](README.txt) for setup, request examples, retrieval, optional services, and deployment procedures. [LESSON_MAP.csv](LESSON_MAP.csv) maps all 80 lessons to actual source and commands.

[CLOUD-SETUP.txt](CLOUD-SETUP.txt) and [cloud-plan.json](cloud-plan.json) describe the small initial hosted configuration: one Flex App replica, attached PostgreSQL and Laravel Valkey, and one App-cluster background worker. Standalone source and clean Git-history scans passed; account authentication, repository publication and actual hosted rollout remain pending.

Validation: 30 tests passed on both Linux and native Windows GNU. The release Docker image passed production-configured HTTP checks, restart persistence and SQLite backup/restore. Default model tests use framework HTTP fakes. A separate private configuration passed 29 live OpenAI lesson checks, persisted embedding/RAG, and actual queue/workflow completion. See [VALIDATION.txt](VALIDATION.txt) and [runtime evidence](RUNTIME-VALIDATION.json).

Keep `vendor/sqlx-sqlite` with the Cargo files: its explicit 0.9.1 compatibility patch preserves Windows SQLite paths. Provenance and licenses are described in [patch notes](vendor/sqlx-sqlite/PATCH-NOTES.txt).

The official Laravel starter's MIT license is retained in [LICENSE.md](LICENSE.md).

Run the local production lessons with Docker, Git and Python:

```sh
python -m pip install -r scripts/requirements-production.txt
python scripts/verify-production.py
```

The verifier builds the production-services profile and provisions disposable PostgreSQL/Redis. It exercises replica state, queue processing, pool limits, shutdown, connection boundaries, Reverb, latency and an isolated Git rollback. No external credentials are required. See [README.txt](README.txt) for release commands and cleanup scope.

Pinned Laravel Rust 0.2.0 does not read `SERVER_IDLE_TIMEOUT`. The supplied
`profiles/nginx-production.conf` enforces header and keep-alive timeouts; its
upstream expects the application network alias `capstone`. The verifier checks
these boundaries, the native connection cap, graceful drain and a real rebuilt
Git rollback. Eleven local production checks and all 30 feature-enabled native
tests passed; compact evidence is in `RUNTIME-VALIDATION.json`.
