# Vertical Slice API — Axum + SQLx (Postgres)

API in **Rust** organized with **Vertical Slice Architecture (VSA)** and **clean architecture** principles.  
Tech stack: **Axum 0.8**, **SQLx 0.8**, **Tokio**, **Validator**, **Tower-HTTP**.

---

## 🧭 Table of Contents

- [Features](#features)
- [Architecture (Vertical Slice)](#architecture-vertical-slice)
- [Project Structure](#project-structure)
- [Requirements](#requirements)
- [Configuration](#configuration)
- [Run](#run)
- [Endpoints](#endpoints)
- [Usage Examples](#usage-examples)
- [Migrations](#migrations)
- [Tests & Quality](#tests--quality)
- [Add a New Slice](#add-a-new-slice)

---

## ✅ Features

- **True Vertical Slices**: each feature encapsulates HTTP handler, DTO/validation, model, and SQL queries.
- **Minimal cross-cutting**: configuration, error handling, app state (pool), and migrations only.
- **Observability**: `TraceLayer`, compression, and CORS.
- **Auto migrations** using `sqlx::migrate!`.
- **Validation** via `validator`.
- Included slices:
  - **Activities**: `POST /api/v1/activities`, `GET /api/v1/activities/:id`
  - **Workouts**: `POST /api/v1/workouts`, `GET /api/v1/workouts/:id`,
    `DELETE /api/v1/workouts/:id`, `GET /api/v1/workouts?limit=&offset=`

---

## 🧩 Architecture (Vertical Slice)

Business logic lives **inside the slice**:

- `features/<slice>/create_*.rs` → Command: endpoint + DTO + validation + handler  
- `features/<slice>/get_*.rs` → Query: endpoint + handler  
- `features/<slice>/repo.rs` → SQL for the slice (kept close to the use case)  
- `features/<slice>/model.rs` → Slice entity

Cross-cutting layers (presentation, infra, shared) **do not** contain business rules.

---

## 🗂️ Project Structure

```
src/
 ├─ features/                 # Vertical slices
 │   ├─ activities/
 │   │   ├─ create_activity.rs
 │   │   ├─ get_activity.rs
 │   │   ├─ model.rs
 │   │   └─ repo.rs
 │   └─ workouts/
 │       ├─ create_workout.rs
 │       ├─ get_workout.rs
 │       ├─ delete_workout.rs
 │       ├─ list_workouts.rs
 │       ├─ model.rs
 │       └─ repo.rs
 ├─ presentation/             # Root router (+ middlewares). Returns Router<()>
 │   └─ mod.rs
 ├─ infrastructure/
 │   └─ db.rs                 # SQLx migrations
 ├─ shared/                   # Minimal cross-cutting
 │   ├─ config.rs             # Settings (.env)
 │   ├─ error.rs              # AppError -> IntoResponse
 │   └─ types.rs              # AppState { pool }
 ├─ features/mod.rs           # Feature routers aggregator (Router<AppState>)
 ├─ startup.rs                # Bootstrap (like Program.cs)
 └─ main.rs
migrations/
 ├─ 0001_init.sql             # activities table
 └─ 0002_workouts.sql         # workouts table
```

---

## 📦 Requirements

- **Rust** 1.75+ (stable)
- **Postgres** 13+ (16 recommended)
- **Docker** (optional, to run Postgres locally)

---

## ⚙️ Configuration

Create a `.env` (or use `.env.example`):

```
DATABASE_URL=postgres://postgres:postgres@localhost:5432/vslice_db
APP_PORT=8080
```

> Run Postgres with Docker:
```bash
docker run --name pg-vslice   -e POSTGRES_PASSWORD=postgres -e POSTGRES_USER=postgres -e POSTGRES_DB=vslice_db   -p 5432:5432 -d postgres:16
```

---

## ▶️ Run

```bash
cargo run
# listening on http://0.0.0.0:8080
```

Migrations are applied automatically at startup.

---

## 🔌 Endpoints

- Health: `GET /api/health`
- **Activities**
  - `POST /api/v1/activities`
  - `GET  /api/v1/activities/:id`
- **Workouts**
  - `POST   /api/v1/workouts`
  - `GET    /api/v1/workouts/:id`
  - `DELETE /api/v1/workouts/:id`
  - `GET    /api/v1/workouts?limit=20&offset=0`

---

## 🧪 Usage Examples

**PowerShell / Bash (curl)**

```bash
# Health
curl http://localhost:8080/api/health

# Create Activity
curl -X POST http://localhost:8080/api/v1/activities   -H "Content-Type: application/json"   -d '{"title":"Morning run","distance_km":5.2,"started_at":"2024-01-01T07:00:00Z"}'

# Get Activity by id
curl http://localhost:8080/api/v1/activities/<uuid>

# Create Workout
curl -X POST http://localhost:8080/api/v1/workouts   -H "Content-Type: application/json"   -d '{"name":"Pull day","minutes":60,"calories":500}'

# List Workouts
curl "http://localhost:8080/api/v1/workouts?limit=10&offset=0"

# Get Workout by id
curl http://localhost:8080/api/v1/workouts/<uuid>

# Delete Workout
curl -X DELETE http://localhost:8080/api/v1/workouts/<uuid>
```

---

## 🧭 Migrations

Uses SQLx macro:

```rust
sqlx::migrate!("./migrations").run(&pool).await?;
```

- Add new files under `migrations/` (e.g., `0003_something.sql`).
- Migrations run automatically on startup.

---

## 🧰 Tests & Quality

Strict Clippy:

```bash
cargo clippy --all-targets -- -D warnings
```

Tests (e.g., smoke test for `/api/health`):

```bash
cargo test
```

> Tip: use `AppState::for_tests_lazy(...)` (behind `cfg(any(test, feature = "test-utils"))`) to build the router without opening a real DB connection.

---

## ➕ Add a New Slice

1. Create `src/features/<new>/`
2. Inside, create files for the use cases:
   - `create_*.rs` (POST/PUT) with DTO + validation + handler
   - `get_*.rs` (GET) with handler
   - `delete_*.rs` (DELETE) if needed
   - `model.rs` and `repo.rs`
3. Export the slice router:
   ```rust
   // src/features/<new>/mod.rs
   use axum::Router;
   use crate::shared::types::AppState;

   pub fn router() -> Router<AppState> {
       Router::<AppState>::new()
           // .route(...) or .merge(subrouters)
   }
   ```
4. Register it in `src/features/mod.rs`:
   ```rust
   pub mod <new>;
   pub fn router() -> Router<AppState> {
       Router::<AppState>::new()
           .nest("/v1", <new>::router())
           // ...
   }
   ```

---