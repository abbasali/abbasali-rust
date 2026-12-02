# abbasali.net

My personal site, rebuilt with [Laravel for Rust](https://laravel.com/rust). It used to be a Jekyll site on GitHub Pages.

There's no database and no CMS. Everything lives in `resources/content` as Markdown, YAML and one JSON Resume file.

## Writing

- **Blog post:** add `resources/content/posts/YYYY-MM-DD-slug.md` with `title`, `date`, `description` and `tags` in the front matter. It shows up at `/blog/YYYY/slug/`.
- **News item:** add `resources/content/news/YYYY-MM-DD-slug.md` with `title` and `date`.
- **Page:** add `resources/content/pages/slug.md` with `title` and `description`. It shows up at `/slug/`.
- **CV:** edit `resources/content/resume.json`.
- **Bio, nav, highlights:** edit `resources/content/home.md` and `resources/content/site.yaml`.

## Running it

```shell
cp .env.example .env
cargo run -- key:generate
npm install
npm run dev
```

The site runs at http://127.0.0.1:8000. Content edits show up on refresh.

With Laravel Herd, proxy a `.test` domain to it (the Rust server must be running):

```shell
herd proxy abbasali http://127.0.0.1:8000 --secure
```

Then open https://abbasali.test.

Why things are built the way they are: [docs/decisions.md](docs/decisions.md).

## Checks

```shell
cargo test
cargo clippy --all-targets -- -D warnings
npm run check
```

## Deploying

Build with `cargo build --release` and `npm ci && npm run build`. The binary needs `public/`, `resources/views/` and `resources/content/` next to it. In production set `APP_ENV=production`, `APP_DEBUG=false`, `APP_URL=https://abbasali.net` and an `APP_KEY`.
