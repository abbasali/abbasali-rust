# abbasali.net

Abbas Ali's personal site, built with Laravel for Rust 0.1. It's a small server-rendered site with no database: pages come from Markdown, YAML and JSON files in `resources/content`, rendered through MiniJinja views. It runs on Laravel Cloud.

**Read `docs/decisions.md` before changing anything.** It explains why things are built this way, and where every fact in the content comes from.

## Project Layout

- `resources/content/` — All site content (see `docs/decisions.md` §3 for the format of each file).
- `src/content/` — Loads, renders and caches the content. Markdown goes through comrak; code blocks get syntect CSS classes.
- `src/http/handlers/` — One module per resource: `home`, `posts`, `news`, `pages` (the route fallback), `resume`, `feed`, `sitemap`.
- `src/http/middleware/` — `share_site` shares `site` and `current_path` with every view, sets default head metadata, and adds `cache-control` outside debug mode.
- `src/routes/web.rs` — Routes, plus permanent redirects for URLs from the old Jekyll site.
- `src/console/` — `laravel highlight:css` regenerates `resources/css/highlight.css`.
- `resources/views/` — MiniJinja templates: `layouts/app.html`, `partials/`, one view per page, `feed.html`, `sitemap.html`, `errors/404.html`.
- `resources/css/app.css` — Tailwind v4, the light and dark colour tokens, `.prose` styles for Markdown, and print styles for the CV PDF.
- `tests/` — Feature tests for every page, the redirects, the feeds, and a test that every content file parses.
- `docs/decisions.md` — Decision log and content fact sources.

## Working Rules

- **Content:** write plain, first-person language. Short sentences, everyday words, no marketing phrases. Only publish facts the owner confirmed (`docs/decisions.md` §11). Draft new content in chat and get the owner's OK before writing files.
- **Code:** keep handlers thin and resource-shaped, follow the existing patterns, comment only the non-obvious *why*.
- **Every change:** run `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` and `npm run check` before committing. CI runs the same checks.
- **Commits:** short `feat:` / `fix:` / `chore:` messages, with no AI attribution or Co-Authored-By lines.

## Commands

- Dev server with Vite: `npm run dev` (server at http://127.0.0.1:8000). Without Vite: `npm run build` once, then `cargo run`.
- Through Herd: `herd proxy abbasali http://127.0.0.1:8000 --secure` serves it at https://abbasali.test while the Rust server runs. Herd's nginx can't run Rust itself.
- Tests: `cargo test`
- Lint and format: `cargo clippy --all-targets -- -D warnings`, `cargo fmt`, `npm run check`, `npm run types:check`
- Production build: `cargo build --release` and `npm run build`
- Regenerate code highlighting CSS: `cargo run -- highlight:css`

## Deployment

Laravel Cloud, organisation Ranium Systems, application `abbasali.net`, environment `production` (Singapore). Pushing to `main` deploys, so CI and Cloud both run on every push. Full setup: `docs/decisions.md` §13.

## Gotchas

- **Framework docs.** Since 0.1.4 the `laravel-rust` crate ships its Markdown docs, and `node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` prints their folder. When the docs and the API disagree, check the crate source in `~/.cargo/registry/src/*/laravel-rust*-<version>`.
- **New crates show up late.** Aikido Device Protection hides crates for their first few days, so a release made in the last day or two can't be resolved yet. A full `cargo update` fails if any dependency needs one; wait, or update crates one at a time with `cargo update -p <name>`.
- **Trailing slashes.** `/blog` and `/blog/` are the same route. Registering both fails at startup.
- **No catch-all routes.** A `/{page}/` route would shadow files in `public/` (robots.txt, favicon). Content pages are served by the fallback.
- **Host check.** With `APP_ENV=production` the app only answers trusted hosts (see `trusted_hosts` in `src/app.rs`) and returns 400 for others. Set `APP_URL` correctly when testing a release build locally.
- **MiniJinja, not Jinja2.** There are no Python string methods: use `x is startingwith("..")`, not `x.startswith(..)`. Fixed `px` text sizes ignore the smaller print root size, which is why the print CSS overrides `.text-[15px]` and `.text-[17px]`.
- **Session driver.** The app is built without database features, so `SESSION_DRIVER=database` makes it refuse to start. Keep `cookie`.
- **Shell.** The owner's shell aliases `cp` and `rm` to interactive mode. Use `/bin/cp -f` and `/bin/rm -f` in scripts.

## Skills

Load `.agents/skills/writing-laravel-rust-apps` and `.agents/skills/testing-laravel-rust-apps` before changing Rust code. To upgrade `laravel-rust`, follow `.agents/skills/upgrading-laravel-rust`.
