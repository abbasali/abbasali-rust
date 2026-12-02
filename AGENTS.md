# abbasali.net

Abbas Ali's personal site, built with Laravel for Rust. It is a small server-rendered site with no database: pages come from Markdown and YAML files in `resources/content`, rendered through MiniJinja views.

## Project Layout

- `resources/content/` — All site content. `site.yaml` (name, nav, socials, highlights, analytics), `home.md` (the about text), `resume.json` (JSON Resume, rendered at `/cv/`), `posts/YYYY-MM-DD-slug.md`, `news/YYYY-MM-DD-slug.md` and `pages/*.md` (served at `/{slug}/`).
- `src/content/` — Loads and caches the content. Markdown is rendered with comrak; code blocks get syntect CSS classes.
- `src/http/handlers/` — One module per resource (`home`, `posts`, `news`, `pages`, `resume`, `feed`, `sitemap`).
- `src/http/middleware/` — `share_site` shares `site` and `current_path` with every view and sets default head metadata.
- `src/routes/web.rs` — Routes plus permanent redirects for URLs from the old Jekyll site. Content pages are served by the fallback, so files in `public/` win.
- `src/console/` — `laravel highlight:css` regenerates `resources/css/highlight.css`.
- `resources/views/` — MiniJinja templates (`layouts/app.html`, partials, pages, `feed.html`, `sitemap.html`, `errors/404.html`).
- `resources/css/app.css` — Tailwind v4 with light and dark tokens; dark mode is the `.dark` class on `<html>`.

## Content Rules

- Write in plain, first-person language. Short sentences, everyday words, no marketing phrases.
- Only state facts that can be checked. Don't invent numbers.
- In debug mode content reloads on every request; in production it's read once at startup, so redeploy to publish.

## Commands

- Dev server with Vite: `npm run dev` (or `cargo run` and `npm run dev:vite`)
- Tests: `cargo test`
- Lint and format Rust: `cargo clippy --all-targets -- -D warnings`, `cargo fmt`
- Frontend checks: `npm run types:check`, `npm run check`
- Production build: `cargo build --release` and `npm run build`

## Framework Docs

The `laravel-rust` 0.1.0 crate does not bundle its Markdown docs, so `.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh` points at a missing folder. Read the guides from https://github.com/laravel/rust-framework/tree/0.x/docs instead (for example with `gh api repos/laravel/rust-framework/contents/docs/views.md?ref=0.x -H 'Accept: application/vnd.github.raw'`), and check the crate source in `~/.cargo/registry` when the docs and the 0.1.0 API disagree.

Load `.agents/skills/writing-laravel-rust-apps` and `.agents/skills/testing-laravel-rust-apps` before changing code.
