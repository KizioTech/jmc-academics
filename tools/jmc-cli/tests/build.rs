//! Integration tests for `jmc build` (docs/build-output.md and docs/web-design.md).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use image::{ImageFormat, Rgb, RgbImage};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tempfile::TempDir;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("workspace root exists")
}

fn run_jmc<I, S>(args: I) -> Output
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    Command::new(env!("CARGO_BIN_EXE_jmc"))
        .args(args)
        .current_dir(workspace_root())
        .output()
        .expect("jmc runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).replace("\r\n", "\n")
}

fn build(content: &Path, out: &Path, previous: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_jmc"));
    command
        .arg("build")
        .arg(content)
        .arg("--out")
        .arg(out)
        .current_dir(workspace_root());
    if let Some(previous) = previous {
        command.arg("--previous-manifest").arg(previous);
    }
    command.output().expect("jmc runs")
}

fn build_with_drafts(content: &Path, out: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_jmc"))
        .arg("build")
        .arg(content)
        .arg("--out")
        .arg(out)
        .arg("--include-drafts")
        .current_dir(workspace_root())
        .output()
        .expect("jmc runs")
}

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(path, content).expect("write fixture file");
}

fn note(
    id: &str,
    title: &str,
    resource_type: &str,
    status: &str,
    body: &str,
    extra_front_matter: &str,
) -> String {
    let mut parts = id.split('.');
    let subject = parts.next().expect("subject");
    let topic = parts.next().expect("topic");
    format!(
        "---\nid: {id}\ntitle: {title}\nsubject: {subject}\ntopic: {topic}\nresource_type: {resource_type}\nstatus: {status}\nlanguage: en\ndescription: A test resource for the build.\n{extra_front_matter}---\n\n{body}"
    )
}

fn minimal_content() -> TempDir {
    let temp = tempfile::tempdir().expect("temp dir");
    write(
        &temp.path().join("Mathematics/calculus/alpha.md"),
        &note(
            "mathematics.calculus.alpha",
            "Alpha Note",
            "notes",
            "published",
            "## First heading\n\nSome body text.\n",
            "order: 1\n",
        ),
    );
    temp
}

fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(dir).expect("read output directory") {
            let entry = entry.expect("directory entry");
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let relative = path
                    .strip_prefix(base)
                    .expect("path is under output")
                    .to_string_lossy()
                    .replace('\\', "/");
                out.insert(relative, fs::read(&path).expect("read output file"));
            }
        }
    }
    let mut out = BTreeMap::new();
    if dir.is_dir() {
        walk(dir, dir, &mut out);
    }
    out
}

fn sha256_prefixed(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::from("sha256-");
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("read json")).expect("valid json")
}

fn save_png(path: &Path, width: u32, height: u32, noisy: bool) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create image directory");
    }
    let mut image = RgbImage::new(width, height);
    for (x, y, pixel) in image.enumerate_pixels_mut() {
        if noisy {
            let seed = x.wrapping_mul(73856093) ^ y.wrapping_mul(19349663);
            *pixel = Rgb([
                (seed & 0xff) as u8,
                ((seed >> 8) & 0xff) as u8,
                ((seed >> 16) & 0xff) as u8,
            ]);
        } else {
            *pixel = Rgb([200, 30, 30]);
        }
    }
    image
        .save_with_format(path, ImageFormat::Png)
        .expect("save png");
}

#[test]
fn sample_build_produces_contract_layout_and_content() {
    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let output = build(&workspace_root().join("samples/content"), &out, None);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(stdout(&output).contains("Built 1 resource(s)"));

    let files = snapshot(&out);
    let expected = [
        "index.html",
        "library/index.html",
        "search/index.html",
        "404.html",
        "notes/mathematics/calculus/introduction-to-differentiation/index.html",
        "content/mathematics.calculus.introduction-to-differentiation.html",
        "content/mathematics.calculus.introduction-to-differentiation.toc.json",
        "assets/site.css",
        "assets/site.js",
        "assets/og-image.jpg",
        "assets/katex/katex.min.css",
        "manifest.json",
        "search-index.json",
        "sitemap.xml",
        "robots.txt",
        "_redirects",
    ];
    for path in expected {
        assert!(files.contains_key(path), "missing expected output {path}");
    }
    // The published quiz has no page in Phase 1.
    assert!(!files
        .keys()
        .any(|path| path.contains("differentiation-practice")));

    let manifest = json(&out.join("manifest.json"));
    assert_eq!(manifest["schema_version"], 1);
    assert!(manifest["build"]
        .as_str()
        .is_some_and(|value| !value.is_empty()));
    let resources = manifest["resources"].as_array().expect("resources array");
    assert_eq!(resources.len(), 1);
    let resource = &resources[0];
    assert_eq!(
        resource["id"],
        "mathematics.calculus.introduction-to-differentiation"
    );
    assert_eq!(
        resource["url"],
        "/notes/mathematics/calculus/introduction-to-differentiation/"
    );
    assert_eq!(
        resource["fragment"],
        "/content/mathematics.calculus.introduction-to-differentiation.html"
    );
    assert_eq!(resource["resource_type"], "notes");
    assert_eq!(resource["order"], 1);
    let fragment_bytes =
        fs::read(out.join("content/mathematics.calculus.introduction-to-differentiation.html"))
            .expect("fragment exists");
    assert_eq!(resource["hash"], sha256_prefixed(&fragment_bytes));

    let search = json(&out.join("search-index.json"));
    let entries = search["entries"].as_array().expect("entries array");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["title"], "Introduction to Differentiation");
    assert_eq!(entries[0]["type"], "notes");
    assert_eq!(entries[0]["headings"][0], "The idea");
    assert!(entries[0].get("body").is_none());
    let search_raw = fs::read_to_string(out.join("search-index.json")).expect("read search index");
    assert!(!search_raw.contains("how quickly its output changes"));
    assert!(!search_raw.contains("provided the limit exists"));

    let note_page = fs::read_to_string(
        out.join("notes/mathematics/calculus/introduction-to-differentiation/index.html"),
    )
    .expect("note page exists");
    assert!(note_page.contains("<html lang=\"en\">"));
    assert_eq!(note_page.matches("<h1").count(), 1);
    assert!(note_page.contains("<h1>Introduction to Differentiation</h1>"));
    assert!(note_page.contains("rel=\"canonical\" href=\"https://example.org/notes/mathematics/calculus/introduction-to-differentiation/\""));
    assert!(note_page.contains("<meta property=\"og:type\" content=\"article\">"));
    assert!(note_page.contains("<meta property=\"og:site_name\" content=\"JMC Academics\">"));
    assert!(note_page.contains(
        "<meta property=\"og:image\" content=\"https://example.org/assets/og-image.jpg\">"
    ));
    assert!(note_page.contains("<meta name=\"twitter:card\" content=\"summary_large_image\">"));
    assert!(note_page.contains("class=\"callout callout-definition\""));
    assert!(note_page.contains("<details class=\"callout callout-solution\">"));
    assert!(note_page.contains("class=\"katex\""));
    assert!(note_page.contains("<details class=\"toc-details\">"));
    assert!(note_page.contains("data-print hidden"));
    assert!(!note_page.contains("aria-hidden=\"true\" class=\"anchor\""));
    assert!(note_page.contains("<h2 id=\"the-idea\">The idea</h2>"));

    let fragment = String::from_utf8(fragment_bytes).expect("fragment utf8");
    assert!(!fragment.contains("<html"));
    assert!(!fragment.contains("<h1"));
    assert!(fragment.contains("<h2 id=\"the-idea\">The idea</h2>"));
    assert!(!fragment.contains("aria-hidden=\"true\" class=\"anchor\""));
    assert!(!fragment.contains("```quiz"));
    assert!(!fragment.contains("question:"));

    let toc =
        json(&out.join("content/mathematics.calculus.introduction-to-differentiation.toc.json"));
    let toc = toc.as_array().expect("toc array");
    assert_eq!(toc.len(), 3);
    assert!(toc
        .iter()
        .all(|entry| entry["level"] == 2 || entry["level"] == 3));
    assert_eq!(
        toc[0],
        serde_json::json!({"level": 2, "id": "the-idea", "text": "The idea"})
    );

    let sitemap = fs::read_to_string(out.join("sitemap.xml")).expect("sitemap");
    for expected_url in [
        "https://example.org/",
        "https://example.org/library/",
        "https://example.org/search/",
        "https://example.org/notes/mathematics/calculus/introduction-to-differentiation/",
    ] {
        assert!(
            sitemap.contains(&format!("<loc>{expected_url}</loc>")),
            "sitemap missing {expected_url}"
        );
    }
    assert!(!sitemap.contains("differentiation-practice"));
    let robots = fs::read_to_string(out.join("robots.txt")).expect("robots");
    assert!(robots.contains("Sitemap: https://example.org/sitemap.xml"));
    assert!(fs::read_to_string(out.join("_redirects"))
        .expect("redirects")
        .contains("/auth"));

    // Every KaTeX font referenced by the stylesheet exists in the output.
    let katex_css = fs::read_to_string(out.join("assets/katex/katex.min.css")).expect("katex css");
    let mut checked = 0;
    let mut rest = katex_css.as_str();
    while let Some(index) = rest.find("url(fonts/") {
        let after = &rest[index + "url(fonts/".len()..];
        let end = after.find(')').expect("closing paren");
        let font = &after[..end];
        if font.ends_with(".woff2") {
            assert!(
                out.join("assets/katex/fonts").join(font).is_file(),
                "missing font {font}"
            );
            checked += 1;
        }
        rest = &after[end..];
    }
    assert!(checked > 0);
}

#[test]
fn build_is_deterministic_and_cleans_stale_files() {
    let content = minimal_content();
    let out_a_dir = tempfile::tempdir().expect("temp dir");
    let out_a = out_a_dir.path().join("dist");
    let out_b_dir = tempfile::tempdir().expect("temp dir");
    let out_b = out_b_dir.path().join("dist");

    let first = build(content.path(), &out_a, None);
    assert!(first.status.success(), "{}", stderr(&first));
    let second = build(content.path(), &out_b, None);
    assert!(second.status.success(), "{}", stderr(&second));
    assert_eq!(
        snapshot(&out_a),
        snapshot(&out_b),
        "two builds must be byte-identical"
    );

    // Rebuilding into an existing folder replaces it completely.
    write(&out_a.join("stale.txt"), "old output");
    let rebuilt = build(content.path(), &out_a, None);
    assert!(rebuilt.status.success(), "{}", stderr(&rebuilt));
    assert!(!out_a.join("stale.txt").exists());
    assert_eq!(snapshot(&out_a), snapshot(&out_b));
}

#[test]
fn only_published_page_bearing_resources_are_built() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let resources = [
        ("alpha", "Alpha Note", "notes", "published", ""),
        ("beta", "Beta Draft", "notes", "draft", ""),
        ("gamma", "Gamma Reviewed", "notes", "reviewed", ""),
        (
            "delta",
            "Delta Worked Example",
            "worked_examples",
            "published",
            "",
        ),
        ("epsilon", "Epsilon Reference", "reference", "published", ""),
        ("zeta", "Zeta Tutorial", "tutorial", "published", ""),
        ("eta", "Eta Video", "video", "published", ""),
    ];
    for (slug, title, resource_type, status, extra) in resources {
        write(
            &root.join(format!("{slug}.md")),
            &note(
                &format!("mathematics.calculus.{slug}"),
                title,
                resource_type,
                status,
                "## Section\n\nBody.\n",
                extra,
            ),
        );
    }
    write(
        &root.join("quiz.md"),
        &note(
            "mathematics.calculus.quiz",
            "Quiz Resource",
            "quiz",
            "published",
            "```quiz\nid: q1\ntype: true-false\nquestion: True?\nanswer: true\n```\n",
            "",
        ),
    );

    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let output = build(root, &out, None);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        stdout(&output),
        stderr(&output)
    );
    assert!(stdout(&output).contains("Built 4 resource(s)"));

    let manifest = json(&out.join("manifest.json"));
    let ids: Vec<&str> = manifest["resources"]
        .as_array()
        .expect("resources")
        .iter()
        .map(|resource| resource["id"].as_str().expect("id"))
        .collect();
    assert_eq!(
        ids,
        vec![
            "mathematics.calculus.alpha",
            "mathematics.calculus.delta",
            "mathematics.calculus.epsilon",
            "mathematics.calculus.zeta",
        ]
    );
    assert!(out
        .join("notes/mathematics/calculus/alpha/index.html")
        .is_file());
    assert!(out
        .join("notes/mathematics/calculus/delta/index.html")
        .is_file());
    assert!(out
        .join("notes/mathematics/calculus/epsilon/index.html")
        .is_file());
    assert!(out
        .join("tutorials/mathematics/calculus/zeta/index.html")
        .is_file());
    assert!(!out
        .join("notes/mathematics/calculus/beta/index.html")
        .exists());
    assert!(!out
        .join("notes/mathematics/calculus/gamma/index.html")
        .exists());
    assert!(!out
        .join("notes/mathematics/calculus/eta/index.html")
        .exists());
    assert!(!out
        .join("notes/mathematics/calculus/quiz/index.html")
        .exists());
    assert!(!out.join("content/mathematics.calculus.beta.html").exists());
    assert!(!out.join("content/mathematics.calculus.quiz.html").exists());
    let all_files = snapshot(&out);
    for slug in ["beta", "gamma", "eta", "quiz"] {
        assert!(
            !all_files
                .keys()
                .any(|path| path.contains(&format!(".{slug}."))
                    || path.contains(&format!("/{slug}/"))),
            "unbuilt resource {slug} leaked into dist"
        );
    }

    let library = fs::read_to_string(out.join("library/index.html")).expect("library");
    assert!(library.contains("Alpha Note"));
    assert!(!library.contains("Beta Draft"));
    assert!(library.contains("Delta Worked Example"));
    assert!(library.contains("Epsilon Reference"));
    assert!(library.contains("Zeta Tutorial"));
    // Subject/topic headings are humanised, not raw slugs.
    assert!(library.contains(">Mathematics</h2>"));
    assert!(library.contains(">Calculus</h3>"));
}

#[test]
fn pager_related_and_library_order_follow_order_field() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let entries = [
        ("gamma", "Gamma Note", "order: 3\n"),
        (
            "alpha",
            "Alpha Note",
            "order: 1\nrelated:\n  - mathematics.calculus.gamma\n",
        ),
        ("beta", "Beta Note", "order: 2\n"),
    ];
    for (slug, title, extra) in entries {
        write(
            &root.join(format!("{slug}.md")),
            &note(
                &format!("mathematics.calculus.{slug}"),
                title,
                "notes",
                "published",
                "## Content\n\nText.\n",
                extra,
            ),
        );
    }
    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let output = build(root, &out, None);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        stdout(&output),
        stderr(&output)
    );

    let alpha = fs::read_to_string(out.join("notes/mathematics/calculus/alpha/index.html"))
        .expect("alpha page");
    assert!(alpha.contains("href=\"/notes/mathematics/calculus/beta/\""));
    assert!(alpha.contains("class=\"pager-next\""));
    assert!(!alpha.contains("class=\"pager-prev\""));
    assert!(alpha.contains("class=\"related\""));
    assert!(alpha.contains("href=\"/notes/mathematics/calculus/gamma/\""));

    let beta = fs::read_to_string(out.join("notes/mathematics/calculus/beta/index.html"))
        .expect("beta page");
    assert!(beta.contains("class=\"pager-prev\""));
    assert!(beta.contains("class=\"pager-next\""));
    assert!(beta.contains("href=\"/notes/mathematics/calculus/alpha/\""));
    assert!(beta.contains("href=\"/notes/mathematics/calculus/gamma/\""));

    let gamma = fs::read_to_string(out.join("notes/mathematics/calculus/gamma/index.html"))
        .expect("gamma page");
    assert!(gamma.contains("class=\"pager-prev\""));
    assert!(!gamma.contains("class=\"pager-next\""));

    let library = fs::read_to_string(out.join("library/index.html")).expect("library");
    let alpha_pos = library.find("Alpha Note").expect("alpha listed");
    let beta_pos = library.find("Beta Note").expect("beta listed");
    let gamma_pos = library.find("Gamma Note").expect("gamma listed");
    assert!(
        alpha_pos < beta_pos && beta_pos < gamma_pos,
        "library must follow order"
    );
}

#[test]
fn static_pages_are_rendered_linked_and_in_sitemap() {
    let temp = minimal_content();
    let root = temp.path();
    write(
        &root.join("pages/about.md"),
        "# About JMC Academics\n\nWe do not track you and we show no adverts.\n",
    );
    write(
        &root.join("pages/privacy.md"),
        "---\ntitle: Privacy Notice\n---\n\nWe keep no personal data.\n",
    );
    write(
        &root.join("pages/study-guide.md"),
        "# Study Guide\n\nA page with $x^2$ mathematics.\n",
    );

    // Site pages are outside the library schema: validation must skip them.
    let validated = run_jmc([
        std::ffi::OsString::from("validate"),
        root.as_os_str().to_owned(),
    ]);
    assert!(
        validated.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        stdout(&validated),
        stderr(&validated)
    );
    assert!(!stdout(&validated).contains("pages"));
    assert!(!stdout(&validated).contains("about.md"));

    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let output = build(root, &out, None);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        stdout(&output),
        stderr(&output)
    );

    let about = fs::read_to_string(out.join("about/index.html")).expect("about page");
    assert!(about.contains("<title>About JMC Academics · JMC Academics</title>"));
    assert_eq!(about.matches("<h1").count(), 1);
    assert!(about.contains("<h1>About JMC Academics</h1>"));
    assert!(about.contains("We do not track you"));
    assert!(about.contains("<li><a href=\"/about/\">About</a></li>"));
    assert!(about.contains("<li><a href=\"/privacy/\">Privacy</a></li>"));
    assert!(about.contains("href=\"/library/\""));

    let privacy = fs::read_to_string(out.join("privacy/index.html")).expect("privacy page");
    assert!(privacy.contains("<title>Privacy Notice · JMC Academics</title>"));
    assert!(privacy.contains("<h1>Privacy Notice</h1>"));
    assert_eq!(privacy.matches("<h1").count(), 1);
    assert!(privacy.contains("We keep no personal data."));

    let study = fs::read_to_string(out.join("study-guide/index.html")).expect("study page");
    assert!(study.contains("<title>Study Guide · JMC Academics</title>"));
    assert!(study.contains("<h1>Study Guide</h1>"));
    assert!(study.contains("href=\"/assets/katex/katex.min.css\""));
    assert!(study.contains("class=\"katex\""));

    let sitemap = fs::read_to_string(out.join("sitemap.xml")).expect("sitemap");
    for path in ["/about/", "/privacy/", "/study-guide/"] {
        assert!(
            sitemap.contains(&format!("https://example.org{path}")),
            "missing {path}"
        );
    }
    // Pages absent from pages/ do not produce dead menu links.
    assert!(!about.contains("/terms/"));
    assert!(!about.contains("/contact/"));
}

#[test]
fn local_images_are_copied_resized_and_rewritten() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    save_png(&root.join("images/wide.png"), 1700, 10, false);
    write(
        &root.join("images/diagram.svg"),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"96pt\" height=\"48pt\" viewBox=\"0 0 128 64\"><rect width=\"128\" height=\"64\" fill=\"red\"/></svg>\n",
    );
    write(
        &root.join("Mathematics/calculus/alpha.md"),
        &note(
            "mathematics.calculus.alpha",
            "Alpha Note",
            "notes",
            "published",
            "## Diagram\n\n![Wide diagram](../../images/wide.png)\n\n![Vector diagram](../../images/diagram.svg \"A diagram\")\n",
            "",
        ),
    );

    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let output = build(root, &out, None);
    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        stdout(&output),
        stderr(&output)
    );

    let fragment =
        fs::read_to_string(out.join("content/mathematics.calculus.alpha.html")).expect("fragment");
    assert!(fragment.contains("<img src=\"/assets/images/images/wide.png\" alt=\"Wide diagram\" width=\"1600\" height=\"9\" loading=\"lazy\" decoding=\"async\">"), "{fragment}");
    assert!(fragment.contains("<img src=\"/assets/images/images/diagram.svg\" alt=\"Vector diagram\" title=\"A diagram\" width=\"128\" height=\"64\" loading=\"lazy\" decoding=\"async\">"), "{fragment}");

    let wide = image::open(out.join("assets/images/images/wide.png")).expect("copied png");
    assert_eq!((wide.width(), wide.height()), (1600, 9));
    assert!(out.join("assets/images/images/diagram.svg").is_file());
    assert!(!root.join("assets/images").exists());
}

fn assert_build_fails_without_writing(body: &str, expected: &str) {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    write(
        &root.join("alpha.md"),
        &note(
            "mathematics.calculus.alpha",
            "Alpha Note",
            "notes",
            "published",
            body,
            "",
        ),
    );
    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    write(&out.join("sentinel.txt"), "old build");
    let output = build(root, &out, None);
    assert!(
        !output.status.success(),
        "build unexpectedly succeeded: {}",
        stdout(&output)
    );
    let errors = stderr(&output);
    assert!(
        errors.contains(expected),
        "stderr missing {expected:?}:\n{errors}"
    );
    assert_eq!(
        fs::read_to_string(out.join("sentinel.txt")).expect("sentinel untouched"),
        "old build"
    );
    assert!(!out.join("index.html").exists());
}

#[test]
fn invalid_images_fail_without_writing() {
    assert_build_fails_without_writing(
        "## Image\n\n![Missing](does-not-exist.png)\n",
        "image: file not found: does-not-exist.png",
    );
    assert_build_fails_without_writing(
        "## Image\n\n![External](https://example.com/picture.png)\n",
        "image: external image URL is not allowed: https://example.com/picture.png",
    );
    assert_build_fails_without_writing(
        "## Image\n\n![](image.png)\n",
        "image: alt text is required: image.png",
    );
}

#[test]
fn raw_html_fails_build_without_writing() {
    assert_build_fails_without_writing(
        "## Structure\n\nText with <span class=\"x\">raw HTML</span> in it.\n",
        "raw HTML is not allowed at line 14: <span class=\"x\">",
    );
}

#[test]
fn heading_and_code_rules_fail_build_without_writing() {
    assert_build_fails_without_writing(
        "## Fine\n\n#### Skipped\n",
        "heading: skipped from level 2 to level 4 at line 14",
    );
    assert_build_fails_without_writing("# Body H1\n", "heading: H1 is not allowed at line 12");
    assert_build_fails_without_writing(
        "## Code\n\n```\nno language\n```\n",
        "code block at line 14 needs a language name after the opening fence",
    );
}

#[test]
fn image_and_svg_budgets_fail_the_build() {
    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    save_png(&root.join("noisy.png"), 140, 140, true);
    write(&root.join("jmc.toml"), "image_budget_kb = 0\n");
    write(
        &root.join("alpha.md"),
        &note(
            "mathematics.calculus.alpha",
            "Alpha Note",
            "notes",
            "published",
            "## Image\n\n![Noisy image](noisy.png)\n",
            "",
        ),
    );
    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let failed = build(root, &out, None);
    assert!(!failed.status.success());
    assert!(
        stderr(&failed).contains("the limit is 0 KB"),
        "{}",
        stderr(&failed)
    );
    assert!(!out.exists());

    let temp = tempfile::tempdir().expect("temp dir");
    let root = temp.path();
    let mut svg =
        String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><!-- ");
    svg.push_str(&"a".repeat(120 * 1024));
    svg.push_str(" --></svg>\n");
    write(&root.join("huge.svg"), &svg);
    write(
        &root.join("alpha.md"),
        &note(
            "mathematics.calculus.alpha",
            "Alpha Note",
            "notes",
            "published",
            "## Image\n\n![Huge vector](huge.svg)\n",
            "",
        ),
    );
    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let failed = build(root, &out, None);
    assert!(!failed.status.success());
    assert!(
        stderr(&failed).contains("SVG files must be at most 110 KB"),
        "{}",
        stderr(&failed)
    );
    assert!(!out.exists());
}

#[test]
fn page_and_asset_budgets_fail_the_build() {
    let temp = minimal_content();
    write(
        &temp.path().join("jmc.toml"),
        "base_url = \"https://test.example\"\npage_budget_kb = 0\ncss_budget_kb = 0\njs_budget_kb = 0\nkatex_css_budget_kb = 0\nkatex_font_budget_kb = 0\nkatex_fonts_total_budget_kb = 0\n",
    );
    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let output = build(temp.path(), &out, None);
    assert!(!output.status.success());
    let errors = stderr(&output);
    assert!(errors.contains("page budget"), "{errors}");
    assert!(errors.contains("CSS budget"), "{errors}");
    assert!(errors.contains("JS budget"), "{errors}");
    assert!(errors.contains("KaTeX CSS budget"), "{errors}");
    assert!(errors.contains("KaTeX font budget"), "{errors}");
    assert!(errors.contains("KaTeX fonts total budget"), "{errors}");
    assert!(!out.exists());
}

#[test]
fn previous_manifest_blocks_disappearing_ids_and_url_changes() {
    let temp = minimal_content();
    let root = temp.path();
    write(
        &root.join("beta.md"),
        &note(
            "mathematics.calculus.beta",
            "Beta Note",
            "notes",
            "published",
            "## Content\n\nText.\n",
            "order: 2\n",
        ),
    );
    let out_dir = tempfile::tempdir().expect("temp dir");
    let first_out = out_dir.path().join("first");
    let first = build(root, &first_out, None);
    assert!(first.status.success(), "{}", stderr(&first));
    let previous = out_dir.path().join("previous.json");
    fs::copy(first_out.join("manifest.json"), &previous).expect("copy manifest");

    // Same content against its previous manifest succeeds.
    let same_out = out_dir.path().join("same");
    let same = build(root, &same_out, Some(&previous));
    assert!(same.status.success(), "{}", stderr(&same));

    // Changing a note from notes to tutorial changes its URL under the same ID.
    write(
        &root.join("beta.md"),
        &note(
            "mathematics.calculus.beta",
            "Beta Note",
            "tutorial",
            "published",
            "## Content\n\nText.\n",
            "order: 2\n",
        ),
    );
    let moved_out = out_dir.path().join("moved");
    let moved = build(root, &moved_out, Some(&previous));
    assert!(!moved.status.success());
    assert!(
        stderr(&moved).contains("published id 'mathematics.calculus.beta' changed URL from /notes/mathematics/calculus/beta/ to /tutorials/mathematics/calculus/beta/"),
        "{}",
        stderr(&moved)
    );
    assert!(!moved_out.exists());

    // Removing a published file makes its ID disappear.
    fs::remove_file(root.join("beta.md")).expect("remove beta");
    let disappeared_out = out_dir.path().join("disappeared");
    let disappeared = build(root, &disappeared_out, Some(&previous));
    assert!(!disappeared.status.success());
    assert!(
        stderr(&disappeared).contains("published id 'mathematics.calculus.beta' disappeared"),
        "{}",
        stderr(&disappeared)
    );
    assert!(!disappeared_out.exists());
}

#[test]
fn custom_site_settings_control_base_url_and_site_name() {
    let temp = minimal_content();
    write(
        &temp.path().join("jmc.toml"),
        "base_url = \"https://test.example/\"\nsite_name = \"Test Maths\"\n",
    );
    let out_dir = tempfile::tempdir().expect("temp dir");
    let out = out_dir.path().join("dist");
    let output = build(temp.path(), &out, None);
    assert!(output.status.success(), "{}", stderr(&output));
    let home = fs::read_to_string(out.join("index.html")).expect("home");
    assert!(home.contains("<title>Test Maths — Mathematics notes and tutorials</title>"));
    assert!(home.contains("Test Maths"));
    assert!(home.contains("rel=\"canonical\" href=\"https://test.example/\""));
    assert!(home.contains("<meta property=\"og:type\" content=\"website\">"));
    assert!(home.contains("<meta property=\"og:site_name\" content=\"Test Maths\">"));
    assert!(home.contains(
        "<meta property=\"og:image\" content=\"https://test.example/assets/og-image.jpg\">"
    ));
    assert!(home.contains("<meta name=\"twitter:card\" content=\"summary_large_image\">"));
    let robots = fs::read_to_string(out.join("robots.txt")).expect("robots");
    assert!(robots.contains("Sitemap: https://test.example/sitemap.xml"));
}

#[test]
fn refuses_to_overwrite_the_content_folder_and_reports_bad_usage() {
    let temp = minimal_content();
    let content = temp.path();
    let output = build(content, content, None);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("output folder must not be the content folder"));
    assert!(content.join("Mathematics/calculus/alpha.md").is_file());

    let missing_folder = temp.path().join("missing");
    let out_dir = tempfile::tempdir().expect("temp dir");
    let output = build(&missing_folder, &out_dir.path().join("dist"), None);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("content folder not found"));

    let usage = run_jmc(["build"]);
    assert_eq!(usage.status.code(), Some(2));
    assert!(stderr(&usage).contains("usage: jmc build"));
    let unknown = run_jmc(["build", "x", "--out", "y", "--wat"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(stderr(&unknown).contains("unknown option"));
}

#[test]
fn include_drafts_renders_draft_resources_and_reports_their_math_errors() {
    let temp = minimal_content();
    write(
        &temp.path().join("Mathematics/calculus/beta.md"),
        &note(
            "mathematics.calculus.beta",
            "Beta Draft",
            "notes",
            "draft",
            "## Draft\n\nMath $\\sech x + \\csch x + \\arcsec x$.\n",
            "order: 2\n",
        ),
    );
    let out_dir = tempfile::tempdir().expect("temp dir");
    let published_out = out_dir.path().join("published");
    let output = build(temp.path(), &published_out, None);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(published_out
        .join("notes/mathematics/calculus/alpha/index.html")
        .is_file());
    assert!(!published_out
        .join("notes/mathematics/calculus/beta/index.html")
        .exists());

    let draft_out = out_dir.path().join("drafts");
    let output = build_with_drafts(temp.path(), &draft_out);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(draft_out
        .join("notes/mathematics/calculus/beta/index.html")
        .is_file());
    let fragment = fs::read_to_string(draft_out.join("content/mathematics.calculus.beta.html"))
        .expect("draft fragment");
    assert!(fragment.contains("class=\"katex\""));

    // Draft math errors surface only when drafts are included.
    write(
        &temp.path().join("Mathematics/calculus/beta.md"),
        &note(
            "mathematics.calculus.beta",
            "Beta Draft",
            "notes",
            "draft",
            "## Draft\n\nBad $\\definitelyNotACommand$.\n",
            "order: 2\n",
        ),
    );
    let bad_out = out_dir.path().join("bad");
    let output = build_with_drafts(temp.path(), &bad_out);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("could not be rendered by katex"),
        "{}",
        stderr(&output)
    );
    assert!(!bad_out.exists());
}

#[test]
fn invalid_jmc_toml_and_reserved_page_names_fail() {
    let temp = minimal_content();
    write(&temp.path().join("jmc.toml"), "base_url = \"\"\n");
    let out_dir = tempfile::tempdir().expect("temp dir");
    let output = build(temp.path(), &out_dir.path().join("dist"), None);
    assert!(!output.status.success());
    assert!(stderr(&output).contains("base_url must not be empty"));

    let temp = minimal_content();
    write(
        &temp.path().join("pages/search.md"),
        "# Search\n\nShould not be allowed.\n",
    );
    let output = build(temp.path(), &out_dir.path().join("dist2"), None);
    assert!(!output.status.success());
    assert!(
        stderr(&output).contains("page name 'search' is reserved"),
        "{}",
        stderr(&output)
    );
}
