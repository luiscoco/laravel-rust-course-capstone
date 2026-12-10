LARAVEL RUST — PRACTICAL APP 04: AI TUTOR AND PRODUCTION CAPSTONE
Lessons 221–300. Framework pinned to laravel-rust 0.2.0; Rust 1.99 or later.

START
1. Install the Rust toolchain from the official installation guide.
2. From this directory: python scripts/setup.py
3. cargo run --locked -- migrate
4. cargo run --locked
5. Open http://127.0.0.1:8000

The home page is a standalone HTML app: no frontend build is required.
The source starter's React/Vite files remain available for comparison with App 02.
The default SQLite file is storage/app/database.sqlite. Setup generates a private
APP_KEY in .env. Keep that key for the lifetime of encrypted application data.

OFFLINE EXERCISES
GET /api/catalog/1 through /api/catalog/300 returns actual course titles.
GET /api/labs/257 demonstrates a one-call budget; the second spend is rejected.
GET /api/labs/248 checks real and invented citation IDs.
GET /api/labs/244 demonstrates filtering tenant data before retrieval.
The browser accepts any ID 221–300. Live-only or terminal lessons explicitly
return their prerequisite or procedure instead of claiming an operation ran.
Use LESSON_MAP.csv, LESSON-MAP.txt or lesson-map.json for every lesson's source.

LIVE PROVIDER EXERCISES
Set OPENAI_API_KEY and an available OPENAI_MODEL in .env privately. Set
EMBEDDING_MODEL for retrieval lessons. Restart the server after changing config.
The selected model must support Responses, function tools and strict JSON output
for the relevant examples. Account model access can vary. Live calls use credits.
The authoring workspace's private configuration was verified with gpt-4.1-mini
and text-embedding-3-small. All live lessons use this shared configuration.
No key is included in this source bundle; configure your own private .env.
Lesson 240 uses POST /api/answers with a JSON text field and validates input
before a model request. The lesson browser returns this dedicated endpoint.
Requests use the Authorization: Bearer <COURSE_API_TOKEN> header. The local demo
token is local-course-token. A nonlocal environment refuses that default token.

Example request (replace the token if you changed it):
curl http://127.0.0.1:8000/api/agent-answers -H "Authorization: Bearer local-course-token" -H "Content-Type: application/json" -d '{"text":"Look up lesson 300"}'

POST /api/answers calls the configured model.
POST /api/agent-answers runs a read-only tool loop: maximum five rounds,
maximum three tool calls per round, only lookup_lesson, strict ID validation.
POST /api/live-lessons/{id}/runs runs the mapped live lesson demonstrations.
GET /api/agent-events emits a final SSE answer; this is final-answer streaming,
not an implementation of incremental provider-token streaming.

RAG: INDEX, RETRIEVE, ANSWER, CHECK CITATIONS
Use the document panel in the home page, or POST /api/documents with:
{"source":"routing-notes","body":"Your course notes","framework_version":"0.2.0"}
Then POST /api/rag-answers with:
{"text":"What does a route do?","framework_version":"0.2.0"}
Both endpoints require the course token. The app creates character chunks,
embeds them with the configured provider, and upserts SQLite records. Retrieval
filters tenant, framework version and embedding model, scores cosine similarity
in Rust, and sends the top three records to the model. The JSON result includes
answer, citations, grounded, evidence and usage. Unknown citation IDs are rejected.
Empty evidence produces a deterministic unsupported answer without a model call.
Citation membership validates record identity; it does not prove factual entailment.

This is a single-user teaching app: tenant 1 is chosen on the server. For multiple
users, replace the course token with authenticated actors and their memberships.
The reference scan reads at most 500 matching chunks. For larger collections,
implement indexed vector retrieval with equivalent access filters. Lesson 245
provides an optional PostgreSQL/pgvector schema; it is separate from the working
portable SQLite pipeline. Configure the embedding dimensions consistently.
The lesson 245 schema was verified against PostgreSQL 17 with pgvector 0.8.2:
the authenticated endpoint created the extension, vector(1536) column and
cosine HNSW index. Known test vectors ranked correctly, incorrect dimensions
were rejected, and records survived database restart. These seven checks
used a disposable database without provider calls; see pgvector_validation
in RUNTIME-VALIDATION.json. The reference RAG pipeline remains separate.

QUEUES AND WORKFLOWS
Local defaults use database queue/workflow stores. Run cargo run -- queue:work
in a second terminal for lessons 265 and 266. A queued/started response confirms
dispatch; inspect worker completion separately. Migrations create the jobs,
workflow, document and outbox tables. The outbox lesson teaches the schema and
idempotency boundary; it is not an implemented external payment executor.

TEST AND REVIEW
cargo fmt --check
cargo check --all-targets --locked
cargo test --locked
Linux/WSL convenience: bash scripts/validate-linux.sh
The convenience script uses the workspace toolchain only when it is present;
otherwise it uses your normal Rust installation. Provider tests use framework
HTTP fakes, not live API credits. Read VALIDATION.txt for actual recorded results.
The separate live follow-up passed 29 lesson checks, document embedding and
grounded RAG with checked citations, plus actual queued AI job/workflow
completion. See live_openai_validation in RUNTIME-VALIDATION.json.

PRODUCTION EXERCISES
procedures/lesson281.* through lesson300.* preserve the exact slide commands.
These are exercises to inspect and adapt, not a request to deploy automatically.
Use a private APP_KEY and COURSE_API_TOKEN, persistent storage, TLS, a process
supervisor, and application-specific authorization in your deployment.
Build the API image with docker build -t course-ai-capstone .
Run migrations once before starting web/queue replicas. Inject secrets at runtime;
never add .env to the container image. See .dockerignore.
For a local production rehearsal, create a private .env.production containing
APP_ENV=production, APP_DEBUG=false, a generated APP_KEY, a private
COURSE_API_TOKEN, DB_CONNECTION=sqlite,
DATABASE_URL=sqlite://storage/app/database.sqlite?mode=rwc,
QUEUE_CONNECTION=database, WORKFLOW_STORE=database and
EMBEDDING_MODEL=text-embedding-3-small. Set APP_URL to the local URL.
Then run from this directory (the private file stays outside the image):
  docker volume create course-ai-data
  docker run --rm --env-file .env.production -v course-ai-data:/app/storage/app course-ai-capstone ./app migrate --force
  docker run --rm --name course-ai-local -p 127.0.0.1:8000:8000 --env-file .env.production -v course-ai-data:/app/storage/app course-ai-capstone
The --force flag is required for noninteractive production migrations.
With that server running, scripts/http-smoke.py accepts COURSE_SMOKE_URL and
COURSE_SMOKE_TOKEN from its environment; COURSE_SMOKE_TIMEOUT defaults to 10
seconds per request and can be increased on a busy machine.
These local container, persistence and backup/restore checks passed; see
RUNTIME-VALIDATION.json. Live provider and cloud exercises remain separate.
The Cloud lesson supplies build/start/migration commands for configuration in
your own account; this package has not been deployed to Laravel Cloud.
The capstone now has explicit redis-backend and realtime Cargo features.
Build both with production-services; the release image enables that profile.

OPTIONAL TRACE EXPORT -- LESSON 271
Build the native exporter with cargo build --locked --features observability.
Combine it with production-services when both capabilities are needed.
The default .env.example keeps OTEL_SDK_DISABLED=true. Configure your private
OTLP endpoint and authentication headers before enabling hosted export.
One hosted stack can receive lessons 212 and 271 under distinct service names.
The local verifier needs Python 3, Docker and binaries built with observability:
  python scripts/verify-traces.py --binary target/debug/course-ai-capstone
Optionally add --services-binary <App03-binary> to verify lesson 212 as well.
It uses an owned real Collector and a local authenticated receiver. The capstone
check correlates a successful catalog request and lesson 271's missing-key
failure path; its success/tool loop is covered by an application HTTP-fake test.
It makes no paid model calls and does not claim delivery to a hosted account.
Results are in validation-logs/trace-export.json; see RUNTIME-VALIDATION.json.

HOSTED DEPLOYMENT REVIEW
cloud-plan.json contains the proposed Laravel Cloud build, migration, web and
Redis worker settings. rust-toolchain.toml pins the tested compiler. Cloud's
runtime executable is /var/www/bin/course-ai-capstone, rather than a local
target directory. The plan has not provisioned resources or deployed publicly.
The account, private repository, region and budget must be selected first.
Preserve Cloud's generated APP_KEY and use Cloud secret settings for credentials.
See CLOUD-SETUP.txt for account fields, Starter/trial billing, organization
spending controls and the first synthetic HTTP verification. The small initial
proposal uses one App-cluster background process with attached Laravel Valkey,
avoiding a second worker cluster. A sanitized standalone source snapshot and
clean local Git bundle have been prepared and scanned in the authoring workspace;
neither publishes a repository nor creates a hosted environment.
App 03 remains the browser/private-channel example.
App 02 contains the Post/User eager-loading example for lesson 293.
For rollback, use an isolated clean checkout of a known compatible commit and
verify the current schema remains compatible. Migrations are forward-only.
Run the local load probe only against your own local app. The SQLite backup
procedure uses SQLite's backup API; test restoring it into a separate file.

REPEATABLE LOCAL PRODUCTION VERIFICATION
Prerequisites: Docker Desktop/Engine, Git, Python 3 and websocket-client:
  python -m pip install -r scripts/requirements-production.txt
From this application directory, one command builds the service-enabled release
and exercises the local production lessons:
  python scripts/verify-production.py
It creates its own PostgreSQL/Redis services, two app replicas, a local queue
worker and Reverb. A small queued checkpoint writes to shared Redis cache;
course:checkpoint and course:checkpoint-status are available only in the
production-services build. They require no AI credentials and send no messages.
The verifier also checks pool budgets, controlled in-flight shutdown, the
shutdown deadline, connection/idle limits and twenty recorded latency samples.
Laravel Rust 0.2.0 supports SERVER_MAX_CONNECTIONS and SERVER_SHUTDOWN_TIMEOUT,
but does not read SERVER_IDLE_TIMEOUT. Use profiles/nginx-production.conf for
client-header and keep-alive timeouts; its upstream expects the app's network
alias to be capstone. The verifier tests both proxy boundaries at two seconds.
For deployment, allow at least 25 seconds for a 20-second app shutdown deadline.
Rollback uses an isolated Git repository and a harmless candidate catalog change:
it builds the candidate, switches that checkout to a tagged baseline, rebuilds,
and verifies the original title and shared data against the same schema.
It never switches or resets your working application checkout.
Results are written under validation-logs/. Owned containers, anonymous volumes,
network, candidate image tags, temporary Git checkout and generated credentials
are removed. The verified baseline image remains available locally.

For a normal native release:
  python scripts/build-release.py
This application uses standalone HTML and does not require npm run build.
Configure your own shared service settings using profiles/production.env.example.
Keep real keys in a private environment file; generate APP_KEY and a private
COURSE_API_TOKEN for that environment. All replicas must share those keys.
With that service-enabled release and private Reverb settings:
  python scripts/run-reverb.py
For just the small loopback latency exercise:
  python scripts/load-probe.py --url http://127.0.0.1:8000
The original procedures/ files preserve slide excerpts. Lessons 282, 287, 290,
291, 294, 295 and 296 map to the executable companions and profiles above.

LICENSE AND REFERENCES
Official starter files retain LICENSE.md (MIT). Course teaching examples extend
the starter. Official Laravel logo appears as a framework identifier.
https://laravel.com/rust/docs/
https://developers.openai.com/api/docs/guides/function-calling
https://developers.openai.com/api/docs/guides/structured-outputs
