# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + Vue + TypeScript + Tailwind frontend.

## Project Layout

Backend and frontend both live in `src/`.

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, and middleware.
- `src/routes.rs` — Composes every module's routes and decides who may enter each group.
- `src/backend/<name>/` — One folder per business area (accounts, content, billing, exam, ...), each split into `domain/`, `application/`, `infrastructure/`, and `http/`. Models live in `infrastructure/`.
- `src/shared/` — Errors, transactions, pagination, and API responses shared by modules.
- `src/inertia.rs` — Shared Inertia props and the error page.
- `src/schedule.rs` — Scheduled tasks.
- `src/config/` — Application configuration structs.
- `src/frontend/` — Inertia + Vue + TypeScript app. `app.ts` is the entry point and `app.css` holds the Tailwind theme.
    - `pages/` — Thin page components rendered by name from handlers.
    - `feature/<name>/` — `container/`, `component/`, `util/`, and `data.ts` for one feature.
    - `repository/` — API calls and their types. `shared/`, `layout/`, `components/ui/`, `hooks/`, `lib/` — reusable pieces.
- `resources/views/app.html` — Root HTML template. The framework only reads views from here.
- `database/migrations/` — Database migrations.
- `deploy/` — Compose files and server scripts for staging and production. Read the Deploy section of `README.md` before changing them.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

The skills below describe the framework's default folders (`src/http/handlers/`, `src/models/`, `resources/js/`, React). Follow this layout instead.

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
