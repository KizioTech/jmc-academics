//! `jmc build <content-folder> --out <dir>` — validates the library and writes
//! the static site described in `docs/build-output.md`.

mod assets;
mod config;
mod html;
mod images;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use flate2::write::GzEncoder;
use flate2::Compression;
use jmc_models::{Author, ResourceType, Status};
use jmc_render::math::MathSegment;
use jmc_render::{MathEngineConfig, MathEngineOutput, MathHtmlEngine, RenderError, RenderOptions};
use jmc_validate::split_front_matter;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use self::assets::{
    BASE_TEMPLATE, HOME_TEMPLATE, KATEX_CSS, KATEX_FONTS, LIBRARY_TEMPLATE, LOGO_MARK_SVG,
    NOTE_TEMPLATE, NOT_FOUND_TEMPLATE, OG_IMAGE, PAGE_TEMPLATE, REDIRECTS, SEARCH_TEMPLATE,
    SITE_CSS, SITE_JS,
};
use self::config::SiteConfig;
use self::html::{
    escape_attr, escape_html, fill_template, strip_heading_anchors, title_case_slug,
    FragmentRewriter,
};

const KATEX_HEAD: &str = "<link rel=\"stylesheet\" href=\"/assets/katex/katex.min.css\">\n";
const ICON_DOC: &str = "<svg class=\"icon\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" focusable=\"false\"><path d=\"M6 3h8l4 4v14H6z\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linejoin=\"round\"/><path d=\"M14 3v5h5M9 12h6M9 16h6\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"1.8\" stroke-linecap=\"round\"/></svg>";
const ICON_SEARCH: &str = "<svg class=\"icon\" viewBox=\"0 0 24 24\" aria-hidden=\"true\" focusable=\"false\"><circle cx=\"11\" cy=\"11\" r=\"7\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\"/><path d=\"m16.5 16.5 4 4\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\"/></svg>";
const RESERVED_PAGE_SLUGS: &[&str] = &[
    "library",
    "search",
    "notes",
    "tutorials",
    "content",
    "assets",
    "index",
];

#[derive(Debug, Clone)]
pub struct Summary {
    pub resources: usize,
    pub pages: usize,
    pub images: usize,
    pub files: usize,
    pub bytes: usize,
}

#[derive(Debug, Clone)]
struct BuiltResource {
    id: String,
    title: String,
    subject: String,
    topic: String,
    resource_type: ResourceType,
    academic_level: Option<String>,
    author: Option<Author>,
    language: String,
    description: String,
    tags: Vec<String>,
    order: Option<u32>,
    related: Vec<String>,
    url: String,
    fragment_url: String,
    source_path: PathBuf,
}

#[derive(Debug, Clone, Serialize)]
struct TocEntry {
    level: u8,
    id: String,
    text: String,
}

struct Rendered {
    meta: BuiltResource,
    fragment: String,
    toc: Vec<TocEntry>,
    toc_json: String,
    hash: String,
}

struct StaticPageSource {
    slug: String,
    url: String,
    source_path: PathBuf,
}

struct BuiltStaticPage {
    slug: String,
    url: String,
    title: String,
    fragment: String,
    has_math: bool,
}

#[derive(Serialize)]
struct Manifest<'a> {
    schema_version: u32,
    build: String,
    resources: Vec<ManifestResource<'a>>,
}

#[derive(Serialize)]
struct ManifestResource<'a> {
    id: &'a str,
    title: &'a str,
    subject: &'a str,
    topic: &'a str,
    resource_type: ResourceType,
    #[serde(skip_serializing_if = "Option::is_none")]
    academic_level: Option<&'a str>,
    description: &'a str,
    tags: &'a [String],
    language: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<&'a Author>,
    #[serde(skip_serializing_if = "Option::is_none")]
    order: Option<u32>,
    related: &'a [String],
    url: &'a str,
    fragment: &'a str,
    hash: &'a str,
}

#[derive(Serialize)]
struct SearchIndex<'a> {
    schema_version: u32,
    entries: Vec<SearchEntry<'a>>,
}

#[derive(Serialize)]
struct SearchEntry<'a> {
    id: &'a str,
    url: &'a str,
    title: &'a str,
    description: &'a str,
    subject: &'a str,
    topic: &'a str,
    #[serde(rename = "type")]
    resource_type: ResourceType,
    tags: &'a [String],
    headings: Vec<&'a str>,
}

#[derive(Deserialize)]
struct PreviousManifest {
    #[serde(default)]
    resources: Vec<PreviousResource>,
}

#[derive(Deserialize)]
struct PreviousResource {
    id: String,
    #[serde(default)]
    url: String,
}

/// Runs a complete build. Any problem is returned as a list of one-line
/// messages; when the list is non-empty nothing is written to `out_dir`.
pub fn run(
    content_dir: &Path,
    out_dir: &Path,
    previous_manifest: Option<&Path>,
    include_drafts: bool,
) -> Result<Summary, Vec<String>> {
    let root = content_dir.canonicalize().map_err(|err| {
        vec![format!(
            "content folder not found: {} ({err})",
            content_dir.display()
        )]
    })?;
    if !root.is_dir() {
        return Err(vec![format!("not a folder: {}", content_dir.display())]);
    }
    if let Ok(existing_out) = out_dir.canonicalize() {
        if existing_out == root {
            return Err(vec![format!(
                "output folder must not be the content folder: {}",
                out_dir.display()
            )]);
        }
        if root.starts_with(&existing_out) {
            return Err(vec![format!(
                "output folder must not contain the content folder: {}",
                out_dir.display()
            )]);
        }
    }

    // 1. Validate the whole library before writing anything.
    let report = jmc_validate::validate_folder(&root)
        .map_err(|err| vec![format!("could not validate content: {err}")])?;
    let mut errors: Vec<String> = Vec::new();
    for file in &report.files {
        for issue in &file.issues {
            errors.push(format!("{}: {issue}", display_path(&file.path)));
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    let config = SiteConfig::load(&root).map_err(|err| vec![err])?;
    let engine = config.math_engine_config().map_err(|err| vec![err])?;

    // 2. Collect published, page-bearing resources (sorted by ID).
    let mut resources: Vec<BuiltResource> = Vec::new();
    for file in &report.files {
        let Some(fm) = &file.parsed else {
            errors.push(format!(
                "{}: front matter could not be read as a content record",
                display_path(&file.path)
            ));
            continue;
        };
        if fm.status != Status::Published && !include_drafts {
            continue;
        }
        let Some(section) = fm.resource_type.url_section() else {
            continue;
        };
        let Some((subject, topic, slug)) = fm.id_parts() else {
            errors.push(format!(
                "{}: id must have three parts (subject.topic.slug)",
                display_path(&file.path)
            ));
            continue;
        };
        let url = fm
            .page_path()
            .unwrap_or_else(|| format!("/{section}/{subject}/{topic}/{slug}/"));
        resources.push(BuiltResource {
            id: fm.id.clone(),
            title: fm.title.clone(),
            subject: fm.subject.clone(),
            topic: fm.topic.clone(),
            resource_type: fm.resource_type,
            academic_level: fm.academic_level.clone(),
            author: fm.author.clone(),
            language: fm.language.clone(),
            description: fm.description.clone(),
            tags: fm.tags.clone(),
            order: fm.order,
            related: fm.related.clone(),
            url,
            fragment_url: format!("/content/{}.html", fm.id),
            source_path: file
                .path
                .canonicalize()
                .unwrap_or_else(|_| file.path.clone()),
        });
    }
    resources.sort_by(|a, b| a.id.cmp(&b.id));

    let mut link_map: HashMap<PathBuf, String> = HashMap::new();
    for resource in &resources {
        link_map.insert(resource.source_path.clone(), resource.url.clone());
    }

    // 3. Static pages live in pages/*.md and are outside the library schema.
    let static_sources = collect_static_pages(&root, &mut link_map, &mut errors);

    let mut rewriter = FragmentRewriter::new(&root, &config);

    // 4. Read sources and pre-render all unique maths expressions in a single batch.
    struct LoadedDoc {
        source_path: PathBuf,
        label: String,
        body: String,
        line_offset: usize,
    }
    let mut loaded_resources: Vec<(BuiltResource, LoadedDoc)> = Vec::new();
    for resource in &resources {
        let label = display_path(&resource.source_path);
        let source = match fs::read_to_string(&resource.source_path) {
            Ok(source) => source,
            Err(err) => {
                errors.push(format!("{label}: could not read file: {err}"));
                continue;
            }
        };
        let Some(split) = split_front_matter(&source) else {
            errors.push(format!(
                "{label}: no front matter block at the top of the file"
            ));
            continue;
        };
        let line_offset = source[..split.body_offset].matches('\n').count();
        loaded_resources.push((
            resource.clone(),
            LoadedDoc {
                source_path: resource.source_path.clone(),
                label,
                body: split.body.to_owned(),
                line_offset,
            },
        ));
    }

    let mut loaded_static: Vec<(StaticPageSource, String, LoadedDoc)> = Vec::new();
    for page in &static_sources {
        let label = display_path(&page.source_path);
        let source = match fs::read_to_string(&page.source_path) {
            Ok(source) => source,
            Err(err) => {
                errors.push(format!("{label}: could not read file: {err}"));
                continue;
            }
        };
        let (title, body) = extract_page_title(&source);
        let title = title.unwrap_or_else(|| title_case_slug(&page.slug));
        loaded_static.push((
            StaticPageSource {
                slug: page.slug.clone(),
                url: page.url.clone(),
                source_path: page.source_path.clone(),
            },
            title,
            LoadedDoc {
                source_path: page.source_path.clone(),
                label,
                body,
                line_offset: 0,
            },
        ));
    }

    let all_bodies: Vec<&str> = loaded_resources
        .iter()
        .map(|(_, doc)| doc.body.as_str())
        .chain(loaded_static.iter().map(|(_, _, doc)| doc.body.as_str()))
        .collect();
    let math_cache = match build_math_cache(&engine, &all_bodies) {
        Ok(cache) => cache,
        Err(err) => {
            errors.push(err);
            return Err(errors);
        }
    };

    // 4b. Render published fragments and TOCs using the shared math cache.
    let mut rendered: Vec<Rendered> = Vec::new();
    for (resource, doc) in &loaded_resources {
        let label = &doc.label;
        let mut options = RenderOptions::publishing();
        options.source_path = Some(label.clone());
        let result =
            match jmc_render::render_markdown_with_math_engine(&doc.body, &options, &math_cache) {
                Ok(result) => result,
                Err(err) => {
                    errors.push(format!("{label}: {err}"));
                    continue;
                }
            };
        for issue in &result.structured_issues {
            errors.push(format!(
                "{label}: {} block at line {}: {}",
                issue.language,
                issue.line + doc.line_offset,
                issue.message
            ));
        }
        for issue in &result.math_issues {
            errors.push(format!(
                "{label}: maths at line {} could not be rendered by {}: {} (expression: {})",
                issue.line + doc.line_offset,
                issue.engine,
                issue.message,
                issue.tex
            ));
        }

        let fragment = rewriter.rewrite(&result.html, &doc.source_path, &link_map, label);
        let fragment = normalize_fragment(fragment);
        let toc: Vec<TocEntry> = result
            .toc
            .iter()
            .filter(|item| item.level == 2 || item.level == 3)
            .map(|item| TocEntry {
                level: item.level,
                id: item.id.clone(),
                text: item.text.clone(),
            })
            .collect();
        let toc_json = format!(
            "{}\n",
            serde_json::to_string_pretty(&toc).unwrap_or_else(|_| "[]".to_owned())
        );
        let hash = sha256_prefixed(fragment.as_bytes());
        rendered.push(Rendered {
            meta: resource.clone(),
            fragment,
            toc,
            toc_json,
            hash,
        });
    }

    // 5. Render static pages (About, Privacy, ...).
    let mut built_static: Vec<BuiltStaticPage> = Vec::new();
    for (page, title, doc) in &loaded_static {
        let label = &doc.label;
        let mut options = RenderOptions::publishing();
        options.source_path = Some(label.clone());
        let result =
            match jmc_render::render_markdown_with_math_engine(&doc.body, &options, &math_cache) {
                Ok(result) => result,
                Err(err) => {
                    errors.push(format!("{label}: {err}"));
                    continue;
                }
            };
        for issue in &result.math_issues {
            errors.push(format!(
                "{label}: maths at line {} could not be rendered by {}: {} (expression: {})",
                issue.line, issue.engine, issue.message, issue.tex
            ));
        }
        for issue in &result.structured_issues {
            errors.push(format!(
                "{label}: {} block at line {}: {}",
                issue.language, issue.line, issue.message
            ));
        }
        let fragment = rewriter.rewrite(&result.html, &doc.source_path, &link_map, label);
        let fragment = normalize_fragment(fragment);
        let has_math = !result.math_segments.is_empty() || fragment.contains("class=\"katex");
        built_static.push(BuiltStaticPage {
            slug: page.slug.clone(),
            url: page.url.clone(),
            title: title.clone(),
            fragment,
            has_math,
        });
    }

    // Image, link, and static-page failures found while rewriting the HTML.
    errors.append(&mut rewriter.errors);
    if !errors.is_empty() {
        return Err(errors);
    }

    // 6. Manifest and search index.
    let manifest = Manifest {
        schema_version: 1,
        build: detect_build_id(&root),
        resources: rendered
            .iter()
            .map(|item| ManifestResource {
                id: &item.meta.id,
                title: &item.meta.title,
                subject: &item.meta.subject,
                topic: &item.meta.topic,
                resource_type: item.meta.resource_type,
                academic_level: item.meta.academic_level.as_deref(),
                description: &item.meta.description,
                tags: &item.meta.tags,
                language: &item.meta.language,
                author: item.meta.author.as_ref(),
                order: item.meta.order,
                related: &item.meta.related,
                url: &item.meta.url,
                fragment: &item.meta.fragment_url,
                hash: &item.hash,
            })
            .collect(),
    };
    let manifest_json = format!(
        "{}\n",
        serde_json::to_string_pretty(&manifest).unwrap_or_else(|_| "{}".to_owned())
    );

    let search_index = SearchIndex {
        schema_version: 1,
        entries: rendered
            .iter()
            .map(|item| SearchEntry {
                id: &item.meta.id,
                url: &item.meta.url,
                title: &item.meta.title,
                description: &item.meta.description,
                subject: &item.meta.subject,
                topic: &item.meta.topic,
                resource_type: item.meta.resource_type,
                tags: &item.meta.tags,
                headings: item.toc.iter().map(|entry| entry.text.as_str()).collect(),
            })
            .collect(),
    };
    let search_index_json = format!(
        "{}\n",
        serde_json::to_string_pretty(&search_index).unwrap_or_else(|_| "{}".to_owned())
    );

    // 7. Previous-manifest check (published IDs may not disappear or move).
    if let Some(previous_path) = previous_manifest {
        check_previous_manifest(previous_path, &manifest, &mut errors);
    }

    // 8. Build all pages into memory.
    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for item in &rendered {
        files.insert(
            format!("content/{}.html", item.meta.id),
            item.fragment.as_bytes().to_vec(),
        );
        files.insert(
            format!("content/{}.toc.json", item.meta.id),
            item.toc_json.as_bytes().to_vec(),
        );
    }
    for (key, asset) in &rewriter.images {
        files.insert(format!("assets/images/{key}"), asset.bytes.clone());
    }

    let available_pages: BTreeSet<String> =
        built_static.iter().map(|page| page.slug.clone()).collect();
    let header = header_html(&config, &available_pages);
    let footer = footer_html(&config, &available_pages);

    // Home.
    let ordered = library_order(&rendered);
    let start_here = start_here_html(&ordered);
    let subject_links = subject_links_html(&ordered);
    let library_stats = library_stats_html(&ordered);
    let home_content = fill_template(
        HOME_TEMPLATE,
        &[
            ("heading", escape_html(&config.site_name)),
            (
                "tagline",
                "Clear mathematics notes and tutorials, free to read and easy to print.".to_owned(),
            ),
            ("library_stats", library_stats),
            ("start_here", start_here),
            ("subject_links", subject_links),
        ],
    );
    let home_html = shell_html(
        &config,
        &format!("{} — Mathematics notes and tutorials", config.site_name),
        "Clear mathematics notes and tutorials, free to read and easy to print.",
        &config.absolute_url("/"),
        "page-home",
        "",
        &header,
        &footer,
        &home_content,
        "en",
    );
    files.insert("index.html".to_owned(), home_html.into_bytes());

    // Library.
    let library_content = fill_template(LIBRARY_TEMPLATE, &[("groups", library_html(&rendered))]);
    let library_page = shell_html(
        &config,
        &format!("Library · {}", config.site_name),
        "Every note, worked example, reference, and tutorial in the JMC Academics library.",
        &config.absolute_url("/library/"),
        "page-library",
        "",
        &header,
        &footer,
        &library_content,
        "en",
    );
    files.insert("library/index.html".to_owned(), library_page.into_bytes());

    // Search.
    let search_content = fill_template(SEARCH_TEMPLATE, &[]);
    let search_page = shell_html(
        &config,
        &format!("Search · {}", config.site_name),
        "Search JMC Academics notes and tutorials by title, tag, heading, and description.",
        &config.absolute_url("/search/"),
        "page-search",
        "",
        &header,
        &footer,
        &search_content,
        "en",
    );
    files.insert("search/index.html".to_owned(), search_page.into_bytes());

    // 404.
    let not_found_content = fill_template(NOT_FOUND_TEMPLATE, &[]);
    let not_found_page = shell_html(
        &config,
        &format!("Page not found · {}", config.site_name),
        "The page you asked for could not be found.",
        &config.absolute_url("/404.html"),
        "page-404",
        "",
        &header,
        &footer,
        &not_found_content,
        "en",
    );
    files.insert("404.html".to_owned(), not_found_page.into_bytes());

    // Static pages.
    for page in &built_static {
        let content = fill_template(
            PAGE_TEMPLATE,
            &[
                ("title", escape_html(&page.title)),
                ("fragment", page.fragment.clone()),
            ],
        );
        let html = shell_html(
            &config,
            &format!("{} · {}", page.title, config.site_name),
            &format!("{} — {}", page.title, config.site_name),
            &config.absolute_url(&page.url),
            &format!("page-static page-{}", page.slug),
            if page.has_math { KATEX_HEAD } else { "" },
            &header,
            &footer,
            &content,
            "en",
        );
        files.insert(format!("{}/index.html", page.slug), html.into_bytes());
    }

    // Resource pages.
    for item in &rendered {
        let html = note_page_html(item, &rendered, &config, &header, &footer);
        let relative = format!("{}index.html", item.meta.url.trim_start_matches('/'));
        files.insert(relative, html.into_bytes());
    }

    files.insert("manifest.json".to_owned(), manifest_json.into_bytes());
    let search_index_len = search_index_json.len() as u64;
    files.insert(
        "search-index.json".to_owned(),
        search_index_json.into_bytes(),
    );

    // 9. Sitemap, robots, redirects.
    let mut sitemap_paths: Vec<String> = vec![
        "/".to_owned(),
        "/library/".to_owned(),
        "/search/".to_owned(),
    ];
    sitemap_paths.extend(built_static.iter().map(|page| page.url.clone()));
    sitemap_paths.extend(rendered.iter().map(|item| item.meta.url.clone()));
    sitemap_paths.sort();
    sitemap_paths.dedup();
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in &sitemap_paths {
        sitemap.push_str(&format!(
            "  <url><loc>{}</loc></url>\n",
            escape_xml(&config.absolute_url(path))
        ));
    }
    sitemap.push_str("</urlset>\n");
    files.insert("sitemap.xml".to_owned(), sitemap.into_bytes());

    let robots = format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}\n",
        config.absolute_url("/sitemap.xml")
    );
    files.insert("robots.txt".to_owned(), robots.into_bytes());

    validate_redirects(REDIRECTS, &mut errors);
    files.insert("_redirects".to_owned(), REDIRECTS.as_bytes().to_vec());

    // 10. Static assets.
    files.insert("assets/site.css".to_owned(), SITE_CSS.as_bytes().to_vec());
    files.insert("assets/site.js".to_owned(), SITE_JS.as_bytes().to_vec());
    files.insert("assets/og-image.jpg".to_owned(), OG_IMAGE.to_vec());
    files.insert(
        "assets/katex/katex.min.css".to_owned(),
        KATEX_CSS.as_bytes().to_vec(),
    );
    for (name, bytes) in KATEX_FONTS {
        files.insert(format!("assets/katex/fonts/{name}"), bytes.to_vec());
    }

    // 11. Budgets (gzip-compressed sizes).
    for (path, bytes) in &files {
        if path.ends_with(".html") {
            check_budget(
                path,
                gzip_len(bytes),
                config.page_budget_kb,
                "page",
                &mut errors,
            );
        }
    }
    check_budget(
        "assets/site.css",
        gzip_len(SITE_CSS.as_bytes()),
        config.css_budget_kb,
        "CSS",
        &mut errors,
    );
    check_budget(
        "assets/site.js",
        gzip_len(SITE_JS.as_bytes()),
        config.js_budget_kb,
        "JS",
        &mut errors,
    );
    check_budget(
        "assets/katex/katex.min.css",
        gzip_len(KATEX_CSS.as_bytes()),
        config.katex_css_budget_kb,
        "KaTeX CSS",
        &mut errors,
    );
    let mut font_bytes_total = 0u64;
    for (name, bytes) in KATEX_FONTS {
        let size = bytes.len() as u64;
        font_bytes_total = font_bytes_total.saturating_add(size);
        check_raw_budget(
            &format!("assets/katex/fonts/{name}"),
            size,
            config.katex_font_budget_kb,
            "KaTeX font",
            &mut errors,
        );
    }
    check_raw_budget(
        "assets/katex/fonts",
        font_bytes_total,
        config.katex_fonts_total_budget_kb,
        "KaTeX fonts total",
        &mut errors,
    );
    check_raw_budget(
        "search-index.json",
        search_index_len,
        config.search_index_budget_kb,
        "search index",
        &mut errors,
    );

    if !errors.is_empty() {
        return Err(errors);
    }

    // 12. Write everything atomically via a sibling staging directory so an
    // interrupted write or locked file never leaves `out_dir` half-empty.
    let total_bytes = write_output_atomically(out_dir, &files)?;

    Ok(Summary {
        resources: rendered.len(),
        pages: built_static.len() + rendered.len() + 4,
        images: rewriter.images.len(),
        files: files.len(),
        bytes: total_bytes,
    })
}

struct CachedMathEngine {
    engine_name: String,
    fallback: MathEngineConfig,
    cache: HashMap<(bool, String), MathEngineOutput>,
}

impl MathHtmlEngine for CachedMathEngine {
    fn name(&self) -> &str {
        &self.engine_name
    }

    fn render_batch(&self, segments: &[MathSegment]) -> Result<Vec<MathEngineOutput>, RenderError> {
        let mut results = Vec::with_capacity(segments.len());
        let mut missing: Vec<MathSegment> = Vec::new();
        for seg in segments {
            let key = (seg.display, seg.tex.clone());
            if let Some(cached) = self.cache.get(&key) {
                results.push(MathEngineOutput {
                    id: seg.id,
                    html: cached.html.clone(),
                    error: cached.error.clone(),
                });
            } else {
                missing.push(seg.clone());
            }
        }
        if !missing.is_empty() {
            let (_, extra) = self.fallback.render_batch(&missing)?;
            results.extend(extra);
        }
        Ok(results)
    }
}

fn build_math_cache(
    engine: &MathEngineConfig,
    bodies: &[&str],
) -> Result<CachedMathEngine, String> {
    let mut seen: HashSet<(bool, String)> = HashSet::new();
    let mut unique: Vec<MathSegment> = Vec::new();
    for body in bodies {
        let extracted = jmc_render::math::extract_math_segments(body);
        for seg in extracted.segments {
            let key = (seg.display, seg.tex.clone());
            if seen.insert(key) {
                unique.push(MathSegment {
                    id: unique.len(),
                    tex: seg.tex,
                    display: seg.display,
                    line: seg.line,
                });
            }
        }
    }
    let default_name = match engine {
        MathEngineConfig::KatexNode { .. } => "katex",
        MathEngineConfig::MathJaxNode { .. } => "mathjax",
        MathEngineConfig::ExternalCommand { .. } => "external",
    };
    if unique.is_empty() {
        return Ok(CachedMathEngine {
            engine_name: default_name.to_owned(),
            fallback: engine.clone(),
            cache: HashMap::new(),
        });
    }
    let (name, outputs) = engine
        .render_batch(&unique)
        .map_err(|err| format!("math batch render failed: {err}"))?;
    let mut cache: HashMap<(bool, String), MathEngineOutput> = HashMap::with_capacity(unique.len());
    for out in outputs {
        if let Some(seg) = unique.get(out.id) {
            cache.insert((seg.display, seg.tex.clone()), out);
        }
    }
    Ok(CachedMathEngine {
        engine_name: name.to_owned(),
        fallback: engine.clone(),
        cache,
    })
}

fn write_output_atomically(
    out_dir: &Path,
    files: &BTreeMap<String, Vec<u8>>,
) -> Result<usize, Vec<String>> {
    let parent = out_dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let name = out_dir
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("dist");
    let pid = std::process::id();
    let staging = parent.join(format!(".{name}.jmc-staging-{pid}"));
    let backup = parent.join(format!(".{name}.jmc-backup-{pid}"));

    if staging.exists() {
        let _ = fs::remove_dir_all(&staging);
    }
    if backup.exists() {
        let _ = fs::remove_dir_all(&backup);
    }

    fs::create_dir_all(&staging)
        .map_err(|err| vec![format!("could not create {}: {err}", staging.display())])?;
    let mut total_bytes = 0usize;
    for (relative, bytes) in files {
        let path = staging.join(relative);
        if let Some(dir) = path.parent() {
            if let Err(err) = fs::create_dir_all(dir) {
                let _ = fs::remove_dir_all(&staging);
                return Err(vec![format!("could not create {}: {err}", dir.display())]);
            }
        }
        if let Err(err) = fs::write(&path, bytes) {
            let _ = fs::remove_dir_all(&staging);
            return Err(vec![format!("could not write {}: {err}", path.display())]);
        }
        total_bytes += bytes.len();
    }

    let had_existing = out_dir.exists();
    if had_existing {
        if out_dir.is_dir() {
            if let Err(err) = fs::rename(out_dir, &backup) {
                let _ = fs::remove_dir_all(&staging);
                return Err(vec![format!(
                    "could not replace {}: {err}",
                    out_dir.display()
                )]);
            }
        } else if let Err(err) = fs::remove_file(out_dir) {
            let _ = fs::remove_dir_all(&staging);
            return Err(vec![format!(
                "could not replace {}: {err}",
                out_dir.display()
            )]);
        }
    }

    if let Err(err) = fs::rename(&staging, out_dir) {
        if had_existing && backup.exists() {
            let _ = fs::rename(&backup, out_dir);
        }
        let _ = fs::remove_dir_all(&staging);
        return Err(vec![format!(
            "could not finalize {}: {err}",
            out_dir.display()
        )]);
    }

    if backup.exists() {
        let _ = fs::remove_dir_all(&backup);
    }
    Ok(total_bytes)
}

fn display_path(path: &Path) -> String {
    let text = path.display().to_string();
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        if rest.as_bytes().get(1) == Some(&b':') {
            return rest.to_owned();
        }
    }
    text
}

fn normalize_fragment(fragment: String) -> String {
    let mut fragment = strip_heading_anchors(&fragment);
    while fragment.ends_with('\n') || fragment.ends_with('\r') {
        fragment.pop();
    }
    fragment.push('\n');
    fragment
}

fn sha256_prefixed(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::from("sha256-");
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn gzip_len(bytes: &[u8]) -> u64 {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    if encoder.write_all(bytes).is_err() {
        return u64::MAX;
    }
    match encoder.finish() {
        Ok(compressed) => compressed.len() as u64,
        Err(_) => u64::MAX,
    }
}

fn check_budget(name: &str, bytes: u64, limit_kb: u64, kind: &str, errors: &mut Vec<String>) {
    let limit = limit_kb.saturating_mul(1024);
    if bytes > limit {
        errors.push(format!(
            "{name}: {} KB compressed exceeds the {} KB {kind} budget",
            bytes.div_ceil(1024),
            limit_kb
        ));
    }
}

fn check_raw_budget(name: &str, bytes: u64, limit_kb: u64, kind: &str, errors: &mut Vec<String>) {
    let limit = limit_kb.saturating_mul(1024);
    if bytes > limit {
        errors.push(format!(
            "{name}: {} KB exceeds the {} KB {kind} budget",
            bytes.div_ceil(1024),
            limit_kb
        ));
    }
}

fn detect_build_id(root: &Path) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--short", "HEAD"])
        .output();
    match output {
        Ok(output) if output.status.success() => {
            let id = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if id.is_empty() {
                "local".to_owned()
            } else {
                id
            }
        }
        _ => "local".to_owned(),
    }
}

fn check_previous_manifest(
    previous_path: &Path,
    manifest: &Manifest<'_>,
    errors: &mut Vec<String>,
) {
    let raw = match fs::read_to_string(previous_path) {
        Ok(raw) => raw,
        Err(err) => {
            errors.push(format!(
                "could not read previous manifest {}: {err}",
                previous_path.display()
            ));
            return;
        }
    };
    let previous: PreviousManifest = match serde_json::from_str(&raw) {
        Ok(previous) => previous,
        Err(err) => {
            errors.push(format!(
                "invalid previous manifest {}: {err}",
                previous_path.display()
            ));
            return;
        }
    };
    let current: HashMap<&str, &str> = manifest
        .resources
        .iter()
        .map(|resource| (resource.id, resource.url))
        .collect();
    for old in &previous.resources {
        match current.get(old.id.as_str()) {
            None => errors.push(format!(
                "manifest: published id '{}' disappeared (it was in the previous manifest)",
                old.id
            )),
            Some(url) if *url != old.url => errors.push(format!(
                "manifest: published id '{}' changed URL from {} to {}",
                old.id, old.url, url
            )),
            Some(_) => {}
        }
    }
}

fn is_valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
        && !slug.starts_with('-')
        && !slug.ends_with('-')
}

fn collect_static_pages(
    root: &Path,
    link_map: &mut HashMap<PathBuf, String>,
    errors: &mut Vec<String>,
) -> Vec<StaticPageSource> {
    let pages_dir = root.join("pages");
    let mut sources = Vec::new();
    if !pages_dir.is_dir() {
        return sources;
    }
    let entries = match fs::read_dir(&pages_dir) {
        Ok(entries) => entries,
        Err(err) => {
            errors.push(format!(
                "could not read {}: {err}",
                display_path(&pages_dir)
            ));
            return sources;
        }
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            paths.push(path);
        }
    }
    paths.sort();
    for path in paths {
        let label = display_path(&path);
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            errors.push(format!("{label}: page filename must be valid UTF-8"));
            continue;
        };
        if !is_valid_slug(stem) {
            errors.push(format!(
                "{label}: page name '{stem}' must use lowercase letters, digits, and hyphens"
            ));
            continue;
        }
        if RESERVED_PAGE_SLUGS.contains(&stem) {
            errors.push(format!(
                "{label}: page name '{stem}' is reserved for a generated page"
            ));
            continue;
        }
        let canonical = path.canonicalize().unwrap_or(path.clone());
        let url = format!("/{stem}/");
        link_map.insert(canonical.clone(), url.clone());
        sources.push(StaticPageSource {
            slug: stem.to_owned(),
            url,
            source_path: canonical,
        });
    }
    sources
}

/// Finds the page title from a leading H1 or optional `title:` front matter,
/// and removes the leading H1 so the template's `<h1>` is the only one.
fn extract_page_title(source: &str) -> (Option<String>, String) {
    let (front_matter_title, body) = match split_front_matter(source) {
        Some(split) => {
            let title = jmc_validate::parse_yaml_value(split.yaml)
                .ok()
                .and_then(|value| {
                    value
                        .get("title")
                        .and_then(|v| v.as_str())
                        .map(str::to_owned)
                });
            (title, split.body.to_owned())
        }
        None => (None, source.to_owned()),
    };
    let lines: Vec<&str> = body.split('\n').collect();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_end_matches('\r').trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("# ") {
            let heading = rest.trim().trim_end_matches('#').trim();
            let title = front_matter_title.or_else(|| {
                if heading.is_empty() {
                    None
                } else {
                    Some(heading.to_owned())
                }
            });
            let mut remaining = lines.clone();
            remaining.remove(index);
            return (title, remaining.join("\n"));
        }
        break;
    }
    (front_matter_title, body)
}

fn header_html(config: &SiteConfig, available_pages: &BTreeSet<String>) -> String {
    let mut links = String::from(
        "<li><a href=\"/\">Home</a></li>\n        <li><a href=\"/library/\">Library</a></li>\n        <li><a href=\"/search/\">Search</a></li>",
    );
    if available_pages.contains("about") {
        links.push_str("\n        <li><a href=\"/about/\">About</a></li>");
    }
    format!(
        "<header class=\"site-header\">\n  <div class=\"container\">\n    <a class=\"site-name\" href=\"/\">{logo}<span>{}</span></a>\n    <nav class=\"site-nav\" aria-label=\"Main\">\n      <ul>\n        {links}\n      </ul>\n    </nav>\n    <form class=\"header-search\" action=\"/search/\" method=\"get\" role=\"search\" aria-label=\"Site search\">\n      <label class=\"visually-hidden\" for=\"site-search\">Search</label>\n      <input id=\"site-search\" type=\"search\" name=\"q\" placeholder=\"Search notes\">\n      <button class=\"button header-search-button\" type=\"submit\">{icon_search}<span class=\"visually-hidden\">Search</span></button>\n    </form>\n  </div>\n</header>",
        escape_html(&config.site_name),
        logo = LOGO_MARK_SVG.trim(),
        icon_search = ICON_SEARCH,
    )
}

fn footer_html(config: &SiteConfig, available_pages: &BTreeSet<String>) -> String {
    let mut items = String::new();
    for (slug, label) in [
        ("about", "About"),
        ("privacy", "Privacy"),
        ("terms", "Terms"),
        ("contact", "Contact"),
    ] {
        if available_pages.contains(slug) {
            items.push_str(&format!("<li><a href=\"/{slug}/\">{label}</a></li>"));
        }
    }
    if !config.source_url.is_empty() {
        items.push_str(&format!(
            "<li><a href=\"{}\">Source code</a></li>",
            escape_attr(&config.source_url)
        ));
    }
    format!(
        "<footer class=\"site-footer\">\n  <div class=\"container\">\n    <div class=\"footer-brand-block\">\n      <a class=\"footer-brand\" href=\"/\">{logo}<span>{}</span></a>\n      <p class=\"footer-tagline\">Clear mathematics notes and tutorials, free to read and easy to print.</p>\n    </div>\n    <nav aria-label=\"Footer\"><ul>{items}</ul></nav>\n    <p class=\"footer-copy\">&copy; {} &middot; content licence: decision pending.</p>\n  </div>\n</footer>",
        escape_html(&config.site_name),
        escape_html(&config.site_name),
        logo = LOGO_MARK_SVG.trim(),
    )
}

#[allow(clippy::too_many_arguments)]
fn shell_html(
    config: &SiteConfig,
    title: &str,
    description: &str,
    canonical: &str,
    body_class: &str,
    head_extra: &str,
    header: &str,
    footer: &str,
    content: &str,
    lang: &str,
) -> String {
    let og_type = if body_class.starts_with("page-note") {
        "article"
    } else {
        "website"
    };
    let og_image = config.absolute_url("/assets/og-image.jpg");
    let og_image_alt =
        "JMC Academics: clear notes and worked examples in trigonometry and elementary calculus.";
    fill_template(
        BASE_TEMPLATE,
        &[
            ("lang", escape_attr(lang)),
            ("title", escape_html(title)),
            ("description", escape_attr(description)),
            ("canonical", escape_attr(canonical)),
            ("site_name", escape_attr(&config.site_name)),
            ("og_type", og_type.to_owned()),
            ("og_locale", lang.replace('-', "_")),
            ("og_image", escape_attr(&og_image)),
            ("og_image_alt", escape_attr(og_image_alt)),
            ("head_extra", head_extra.to_owned()),
            ("body_class", escape_attr(body_class)),
            ("header", header.to_owned()),
            ("footer", footer.to_owned()),
            ("content", content.to_owned()),
        ],
    )
}

fn resource_sort_key(item: &Rendered) -> (String, String, u32, String, String) {
    (
        item.meta.subject.clone(),
        item.meta.topic.clone(),
        item.meta.order.unwrap_or(u32::MAX),
        item.meta.title.clone(),
        item.meta.id.clone(),
    )
}

fn library_order(items: &[Rendered]) -> Vec<&Rendered> {
    let mut ordered: Vec<&Rendered> = items.iter().collect();
    ordered.sort_by_key(|item| resource_sort_key(item));
    ordered
}

fn resource_list_items(items: &[&Rendered]) -> String {
    let mut out = String::new();
    for item in items {
        out.push_str(&format!(
            "<li><a class=\"resource-card\" href=\"{}\">\n<span class=\"resource-icon\" aria-hidden=\"true\">{icon}</span>\n<span class=\"resource-body\"><span class=\"resource-head\"><span class=\"resource-link\">{}</span><span class=\"type-badge\">{}</span></span><span class=\"resource-desc\">{}</span></span>\n<span class=\"resource-arrow\" aria-hidden=\"true\">&rarr;</span>\n</a></li>\n",
            escape_attr(&item.meta.url),
            escape_html(&item.meta.title),
            escape_html(item.meta.resource_type.label()),
            escape_html(&item.meta.description),
            icon = ICON_DOC,
        ));
    }
    out
}

fn library_stats_html(ordered: &[&Rendered]) -> String {
    if ordered.is_empty() {
        return String::new();
    }
    let subjects: BTreeSet<&str> = ordered
        .iter()
        .map(|item| item.meta.subject.as_str())
        .collect();
    let topics: BTreeSet<(&str, &str)> = ordered
        .iter()
        .map(|item| (item.meta.subject.as_str(), item.meta.topic.as_str()))
        .collect();
    let resource_word = if ordered.len() == 1 {
        "resource"
    } else {
        "resources"
    };
    let subject_word = if subjects.len() == 1 {
        "subject"
    } else {
        "subjects"
    };
    let topic_word = if topics.len() == 1 { "topic" } else { "topics" };
    format!(
        "{} {} &middot; {} {} &middot; {} {} in the catalogue",
        ordered.len(),
        resource_word,
        subjects.len(),
        subject_word,
        topics.len(),
        topic_word
    )
}

fn start_here_html(ordered: &[&Rendered]) -> String {
    if ordered.is_empty() {
        return String::new();
    }
    let picks: Vec<&Rendered> = ordered.iter().take(4).copied().collect();
    format!(
        "<section class=\"start-here\" aria-labelledby=\"start-here-heading\">\n<div class=\"section-head\">\n<p class=\"eyebrow\">Begin reading</p>\n<h2 id=\"start-here-heading\">Start here</h2>\n<a class=\"view-all\" href=\"/library/\">Browse the library <span aria-hidden=\"true\">&rarr;</span></a>\n</div>\n<ul class=\"resource-list\">\n{}</ul>\n</section>",
        resource_list_items(&picks)
    )
}

fn subject_links_html(ordered: &[&Rendered]) -> String {
    let mut subjects: BTreeMap<&str, (&str, usize, BTreeSet<&str>)> = BTreeMap::new();
    for item in ordered {
        let entry =
            subjects
                .entry(&item.meta.subject)
                .or_insert((&item.meta.subject, 0, BTreeSet::new()));
        entry.1 += 1;
        entry.2.insert(&item.meta.topic);
    }
    if subjects.is_empty() {
        return String::new();
    }
    let mut items = String::new();
    for (slug, (_, count, topics)) in &subjects {
        let name = title_case_slug(slug);
        let icon = if *slug == "mathematics" {
            "&sum;".to_owned()
        } else {
            escape_html(
                &name
                    .chars()
                    .next()
                    .map(|ch| ch.to_uppercase().collect::<String>())
                    .unwrap_or_default(),
            )
        };
        let resource_word = if *count == 1 { "resource" } else { "resources" };
        let topic_word = if topics.len() == 1 { "topic" } else { "topics" };
        let topic_names: Vec<String> = topics.iter().map(|topic| title_case_slug(topic)).collect();
        let topics_preview = escape_html(&topic_names.join(" · "));
        items.push_str(&format!(
            "<li><a class=\"subject-link\" href=\"/library/#subject-{slug}\"><span class=\"subject-link-icon\" aria-hidden=\"true\">{icon}</span><span class=\"subject-link-copy\"><span class=\"subject-link-name\">{name}</span><span class=\"subject-link-meta\">{count} {resource_word} in {} {topic_word}</span><span class=\"subject-link-topics\">{topics_preview}</span></span><span class=\"subject-link-arrow\" aria-hidden=\"true\">&rarr;</span></a></li>\n",
            topics.len(),
            slug = escape_attr(slug),
            name = escape_html(&name),
        ));
    }
    format!(
        "<section class=\"browse-subjects\" aria-labelledby=\"browse-subjects-heading\">\n<div class=\"section-head\">\n<p class=\"eyebrow\">Bookshelves</p>\n<h2 id=\"browse-subjects-heading\">Browse by subject</h2>\n</div>\n<ul class=\"subject-links\">\n{items}</ul>\n</section>"
    )
}

fn library_html(items: &[Rendered]) -> String {
    let ordered = library_order(items);
    let mut grouped: BTreeMap<String, BTreeMap<String, Vec<&Rendered>>> = BTreeMap::new();
    for item in ordered {
        grouped
            .entry(item.meta.subject.clone())
            .or_default()
            .entry(item.meta.topic.clone())
            .or_default()
            .push(item);
    }
    if grouped.is_empty() {
        return "<p>No resources have been published yet.</p>".to_owned();
    }
    let mut out = String::new();
    for (subject, topics) in &grouped {
        let subject_name = title_case_slug(subject);
        let resource_count: usize = topics.values().map(Vec::len).sum();
        let resource_word = if resource_count == 1 {
            "resource"
        } else {
            "resources"
        };
        let topic_word = if topics.len() == 1 { "topic" } else { "topics" };
        let icon_text = if subject == "mathematics" {
            "&sum;".to_owned()
        } else {
            escape_html(
                &subject_name
                    .chars()
                    .next()
                    .map(|ch| ch.to_uppercase().collect::<String>())
                    .unwrap_or_default(),
            )
        };
        out.push_str(&format!(
            "<section class=\"library-group\" aria-labelledby=\"subject-{subject}\">\n<div class=\"subject-banner\">\n<span class=\"subject-icon\" aria-hidden=\"true\">{icon_text}</span>\n<div class=\"subject-copy\">\n<h2 id=\"subject-{subject}\">{subject_name}</h2>\n<p class=\"subject-meta\">{resource_count} {resource_word} across {} {topic_word}</p>\n</div>\n</div>\n<div class=\"library-topics\">\n",
            topics.len(),
            subject = escape_attr(subject),
            subject_name = escape_html(&subject_name),
        ));
        for (topic, resources) in topics {
            out.push_str(&format!(
                "<section class=\"topic-group\" aria-labelledby=\"topic-{subject}-{topic}\">\n<h3 id=\"topic-{subject}-{topic}\">{}</h3>\n<ul class=\"resource-list\">\n{}</ul>\n</section>\n",
                escape_html(&title_case_slug(topic)),
                resource_list_items(resources),
                subject = escape_attr(subject),
                topic = escape_attr(topic),
            ));
        }
        out.push_str("</div>\n</section>\n");
    }
    out
}

fn render_toc(toc: &[TocEntry]) -> String {
    if toc.is_empty() {
        return String::new();
    }
    let mut items = String::new();
    for entry in toc {
        items.push_str(&format!(
            "<li class=\"toc-level-{}\"><a href=\"#{}\">{}</a></li>\n",
            entry.level,
            escape_attr(&entry.id),
            escape_html(&entry.text)
        ));
    }
    format!(
        "<nav class=\"toc\" aria-label=\"Contents\">\n<details class=\"toc-details\">\n<summary>Contents</summary>\n<ol class=\"toc-list\">\n{items}</ol>\n</details>\n</nav>"
    )
}

fn render_related(related: &[String], all: &[Rendered]) -> String {
    let mut items = String::new();
    for id in related {
        if let Some(item) = all.iter().find(|candidate| &candidate.meta.id == id) {
            items.push_str(&format!(
                "<li><a class=\"related-card\" href=\"{}\">\n<span class=\"resource-icon related-icon\" aria-hidden=\"true\">{icon}</span>\n<span class=\"related-body\"><span class=\"related-title\">{}</span><span class=\"type-badge\">{}</span></span>\n<span class=\"related-arrow\" aria-hidden=\"true\">&rsaquo;</span>\n</a></li>\n",
                escape_attr(&item.meta.url),
                escape_html(&item.meta.title),
                escape_html(item.meta.resource_type.label()),
                icon = ICON_DOC,
            ));
        }
    }
    if items.is_empty() {
        return String::new();
    }
    format!(
        "<section class=\"related\" aria-labelledby=\"related-heading\">\n<h2 id=\"related-heading\">Further reading</h2>\n<ul class=\"related-list\">\n{items}</ul>\n</section>"
    )
}

fn render_pager(current: &Rendered, all: &[Rendered]) -> String {
    let mut siblings: Vec<&Rendered> = all
        .iter()
        .filter(|item| {
            item.meta.subject == current.meta.subject && item.meta.topic == current.meta.topic
        })
        .collect();
    siblings.sort_by_key(|item| resource_sort_key(item));
    let Some(position) = siblings
        .iter()
        .position(|item| item.meta.id == current.meta.id)
    else {
        return String::new();
    };
    let previous = position
        .checked_sub(1)
        .and_then(|index| siblings.get(index));
    let next = siblings.get(position + 1);
    if previous.is_none() && next.is_none() {
        return String::new();
    }
    let mut out = String::from("<nav class=\"pager\" aria-label=\"Previous and next\">\n");
    if let Some(previous) = previous {
        out.push_str(&format!(
            "<a class=\"pager-prev\" href=\"{}\"><span class=\"pager-label\"><span aria-hidden=\"true\">&larr;</span> Previous</span><span class=\"pager-title\">{}</span></a>\n",
            escape_attr(&previous.meta.url),
            escape_html(&previous.meta.title),
        ));
    }
    if let Some(next) = next {
        out.push_str(&format!(
            "<a class=\"pager-next\" href=\"{}\"><span class=\"pager-label\">Next <span aria-hidden=\"true\">&rarr;</span></span><span class=\"pager-title\">{}</span></a>\n",
            escape_attr(&next.meta.url),
            escape_html(&next.meta.title),
        ));
    }
    out.push_str("</nav>");
    out
}

fn book_nav_html(ordered: &[&Rendered], current_url: &str) -> String {
    if ordered.is_empty() {
        return String::new();
    }
    let mut grouped: BTreeMap<&str, BTreeMap<&str, Vec<&Rendered>>> = BTreeMap::new();
    for item in ordered {
        grouped
            .entry(item.meta.subject.as_str())
            .or_default()
            .entry(item.meta.topic.as_str())
            .or_default()
            .push(*item);
    }
    let mut items = String::new();
    for (subject, topics) in &grouped {
        let mut topic_items = String::new();
        for (topic, resources) in topics {
            let mut lesson_items = String::new();
            for item in resources {
                let current = if item.meta.url == current_url {
                    " aria-current=\"page\""
                } else {
                    ""
                };
                lesson_items.push_str(&format!(
                    "<li><a href=\"{}\"{}>{}</a></li>\n",
                    escape_attr(&item.meta.url),
                    current,
                    escape_html(&item.meta.title)
                ));
            }
            topic_items.push_str(&format!(
                "<li><span class=\"book-toc-topic-name\">{}</span>\n<ul class=\"book-toc-lessons\">\n{}</ul>\n</li>\n",
                escape_html(&title_case_slug(topic)),
                lesson_items
            ));
        }
        items.push_str(&format!(
            "<li><span class=\"book-toc-subject-name\">{}</span>\n<ul class=\"book-toc-topics\">\n{}</ul>\n</li>\n",
            escape_html(&title_case_slug(subject)),
            topic_items
        ));
    }
    format!(
        "<nav class=\"book-toc\" aria-label=\"Bookshelf contents\">\n<details class=\"book-toc-details\">\n<summary>Bookshelf contents</summary>\n<ul class=\"book-toc-list\">\n{items}</ul>\n</details>\n</nav>"
    )
}

fn note_page_html(
    item: &Rendered,
    all: &[Rendered],
    config: &SiteConfig,
    header: &str,
    footer: &str,
) -> String {
    let fm = &item.meta;
    let canonical = config.absolute_url(&fm.url);
    let breadcrumb = format!(
        "<a href=\"/library/\">Library</a> <span aria-hidden=\"true\">/</span> <span>{}</span> <span aria-hidden=\"true\">/</span> <span>{}</span>",
        escape_html(&title_case_slug(&fm.subject)),
        escape_html(&title_case_slug(&fm.topic)),
    );
    let mut meta_parts = vec![escape_html(fm.resource_type.label())];
    if let Some(level) = &fm.academic_level {
        meta_parts.push(escape_html(&title_case_slug(level)));
    }
    if let Some(author) = &fm.author {
        meta_parts.push(escape_html(&author.name));
    }
    let meta = meta_parts.join("<span class=\"sep\" aria-hidden=\"true\">·</span>");

    let content = fill_template(
        NOTE_TEMPLATE,
        &[
            ("resource_type_label", escape_html(fm.resource_type.label())),
            ("canonical", escape_attr(&canonical)),
            ("breadcrumb", breadcrumb),
            ("title", escape_html(&fm.title)),
            ("meta", meta),
            ("toc", render_toc(&item.toc)),
            ("book_nav", book_nav_html(&library_order(all), &fm.url)),
            ("fragment", item.fragment.clone()),
            ("related", render_related(&fm.related, all)),
            ("pager", render_pager(item, all)),
        ],
    );
    let has_math = item.fragment.contains("class=\"katex");
    shell_html(
        config,
        &format!("{} · {}", fm.title, config.site_name),
        &fm.description,
        &canonical,
        "page-note",
        if has_math { KATEX_HEAD } else { "" },
        header,
        footer,
        &content,
        &fm.language,
    )
}

fn escape_xml(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn validate_redirects(source: &str, errors: &mut Vec<String>) {
    for (index, raw_line) in source.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        let valid_count = parts.len() == 2 || parts.len() == 3;
        let valid_from = parts.first().is_some_and(|from| from.starts_with('/'));
        let valid_to = parts.get(1).is_some_and(|to| {
            to.starts_with('/') || to.starts_with("http://") || to.starts_with("https://")
        });
        let valid_status = parts.get(2).is_none_or(|status| {
            matches!(
                *status,
                "200" | "301" | "302" | "303" | "307" | "308" | "404"
            )
        });
        if !(valid_count && valid_from && valid_to && valid_status) {
            errors.push(format!(
                "assets/_redirects:{}: invalid redirect rule: {}",
                index + 1,
                raw_line
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_leading_h1_as_page_title() {
        let (title, body) = extract_page_title("# About JMC Academics\n\nSome text.\n");
        assert_eq!(title.as_deref(), Some("About JMC Academics"));
        assert_eq!(body, "\nSome text.\n");
    }

    #[test]
    fn falls_back_to_front_matter_title() {
        let (title, body) =
            extract_page_title("---\ntitle: Privacy\n---\n\nWe do not track you.\n");
        assert_eq!(title.as_deref(), Some("Privacy"));
        assert_eq!(body, "\nWe do not track you.\n");
    }

    #[test]
    fn redirects_source_is_valid() {
        let mut errors = Vec::new();
        validate_redirects(REDIRECTS, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        validate_redirects("/bad", &mut errors);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn page_slugs_are_strict() {
        assert!(is_valid_slug("about"));
        assert!(is_valid_slug("privacy-policy"));
        assert!(!is_valid_slug("About"));
        assert!(!is_valid_slug("../secret"));
        assert!(!is_valid_slug("two words"));
    }

    #[test]
    fn gzip_size_is_smaller_than_site_css() {
        assert!(gzip_len(SITE_CSS.as_bytes()) < SITE_CSS.len() as u64);
    }
}
