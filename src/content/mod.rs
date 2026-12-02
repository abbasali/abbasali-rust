mod markdown;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use markdown::render as render_markdown;

static CACHED: OnceLock<Arc<Content>> = OnceLock::new();

/// Everything the site shows, read from `resources/content`.
#[derive(Debug, Serialize)]
pub struct Content {
    pub site: Site,
    pub home: Page,
    pub posts: Vec<Post>,
    pub news: Vec<NewsItem>,
    pub pages: Vec<Page>,
    pub resume: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Site {
    pub name: String,
    pub url: String,
    pub tagline: String,
    pub description: String,
    pub location: String,
    pub avatar: String,
    pub nav: Vec<Link>,
    pub socials: Vec<Link>,
    pub highlights: Vec<Highlight>,
    pub experience: Vec<Role>,
    #[serde(default)]
    pub google_analytics: Option<String>,
    #[serde(default)]
    pub giscus: Option<Giscus>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Highlight {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Role {
    pub title: String,
    pub place: String,
    pub period: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Giscus {
    pub repo: String,
    pub repo_id: String,
    pub category: String,
    pub category_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Page {
    pub slug: String,
    pub title: String,
    pub description: String,
    pub html: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Post {
    pub slug: String,
    pub year: String,
    pub date: String,
    pub title: String,
    pub description: String,
    pub tags: Vec<String>,
    pub comments: bool,
    pub reading_minutes: usize,
    pub url: String,
    pub html: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NewsItem {
    pub slug: String,
    pub date: String,
    pub title: String,
    pub html: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("Couldn't read {path}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("{path} has no front matter")]
    MissingFrontMatter { path: PathBuf },
    #[error("{path} has invalid YAML")]
    Yaml {
        path: PathBuf,
        #[source]
        source: yaml_serde::Error,
    },
    #[error("{path} is not valid JSON")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{path} must be named YYYY-MM-DD-slug.md")]
    PostName { path: PathBuf },
}

/// Returns the site's content, cached for the life of the process outside debug mode...
pub fn current() -> Result<Arc<Content>, ContentError> {
    let app = &laravel::config().app;

    if app.debug {
        return Ok(Arc::new(Content::load(&app.resource_path("content"))?));
    }

    if let Some(content) = CACHED.get() {
        return Ok(content.clone());
    }

    let content = Arc::new(Content::load(&app.resource_path("content"))?);

    Ok(CACHED.get_or_init(|| content).clone())
}

impl Content {
    pub fn load(dir: &Path) -> Result<Self, ContentError> {
        let site = read_yaml(&dir.join("site.yaml"))?;
        let home = load_page(&dir.join("home.md"))?;
        let resume = read_json(&dir.join("resume.json"))?;

        let mut posts = markdown_files(&dir.join("posts"))?
            .iter()
            .map(|path| load_post(path))
            .collect::<Result<Vec<_>, _>>()?;
        posts.sort_by(|a, b| b.date.cmp(&a.date));

        let mut news = markdown_files(&dir.join("news"))?
            .iter()
            .map(|path| load_news_item(path))
            .collect::<Result<Vec<_>, _>>()?;
        news.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.slug.cmp(&b.slug)));

        let pages = markdown_files(&dir.join("pages"))?
            .iter()
            .map(|path| load_page(path))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            site,
            home,
            posts,
            news,
            pages,
            resume,
        })
    }

    pub fn page(&self, slug: &str) -> Option<&Page> {
        self.pages.iter().find(|page| page.slug == slug)
    }

    pub fn post(&self, year: &str, slug: &str) -> Option<&Post> {
        self.posts.iter().find(|post| post.year == year && post.slug == slug)
    }
}

#[derive(Deserialize)]
struct PageMatter {
    title: String,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
struct PostMatter {
    title: String,
    date: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default = "enabled")]
    comments: bool,
}

#[derive(Deserialize)]
struct NewsMatter {
    title: String,
    date: String,
}

fn load_page(path: &Path) -> Result<Page, ContentError> {
    let (matter, body): (PageMatter, _) = read_markdown(path)?;

    Ok(Page {
        slug: file_stem(path),
        title: matter.title,
        description: matter.description,
        html: markdown::render(&body),
    })
}

fn load_post(path: &Path) -> Result<Post, ContentError> {
    let (matter, body): (PostMatter, _) = read_markdown(path)?;
    let stem = file_stem(path);

    let Some(slug) = stem.get(11..).filter(|slug| !slug.is_empty()) else {
        return Err(ContentError::PostName { path: path.to_owned() });
    };
    let year = matter.date.get(..4).unwrap_or_default().to_owned();

    Ok(Post {
        url: format!("/blog/{year}/{slug}/"),
        slug: slug.to_owned(),
        year,
        date: matter.date,
        title: matter.title,
        description: matter.description,
        tags: matter.tags,
        comments: matter.comments,
        reading_minutes: markdown::reading_minutes(&body),
        html: markdown::render(&body),
    })
}

fn load_news_item(path: &Path) -> Result<NewsItem, ContentError> {
    let (matter, body): (NewsMatter, _) = read_markdown(path)?;

    let stem = file_stem(path);
    let slug = stem
        .get(11..)
        .filter(|slug| !slug.is_empty())
        .unwrap_or(&stem)
        .to_owned();

    Ok(NewsItem {
        slug,
        date: matter.date,
        title: matter.title,
        html: markdown::render(&body),
    })
}

fn read_markdown<T: DeserializeOwned>(path: &Path) -> Result<(T, String), ContentError> {
    let source = read(path)?;

    let Some((matter, body)) = markdown::split_front_matter(&source) else {
        return Err(ContentError::MissingFrontMatter { path: path.to_owned() });
    };
    let matter = yaml_serde::from_str(matter).map_err(|source| ContentError::Yaml {
        path: path.to_owned(),
        source,
    })?;

    Ok((matter, body.to_owned()))
}

fn read_yaml<T: DeserializeOwned>(path: &Path) -> Result<T, ContentError> {
    yaml_serde::from_str(&read(path)?).map_err(|source| ContentError::Yaml {
        path: path.to_owned(),
        source,
    })
}

fn read_json(path: &Path) -> Result<serde_json::Value, ContentError> {
    serde_json::from_str(&read(path)?).map_err(|source| ContentError::Json {
        path: path.to_owned(),
        source,
    })
}

fn read(path: &Path) -> Result<String, ContentError> {
    fs::read_to_string(path).map_err(|source| ContentError::Read {
        path: path.to_owned(),
        source,
    })
}

fn markdown_files(dir: &Path) -> Result<Vec<PathBuf>, ContentError> {
    let entries = fs::read_dir(dir).map_err(|source| ContentError::Read {
        path: dir.to_owned(),
        source,
    })?;

    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    files.sort();

    Ok(files)
}

fn file_stem(path: &Path) -> String {
    path.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

fn enabled() -> bool {
    true
}
