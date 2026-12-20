//! Build settings loaded from an optional `jmc.toml` in the content folder.

use std::fs;
use std::path::Path;

use jmc_render::MathEngineConfig;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SiteConfig {
    /// Public origin used for canonical links, the sitemap, and robots.txt.
    pub base_url: String,
    pub site_name: String,
    /// `"katex"` (default) or `"mathjax"`.
    pub math_engine: String,
    /// Compressed size limit for one full HTML page.
    pub page_budget_kb: u64,
    /// Per-image ceiling after resizing/re-encoding.
    pub image_budget_kb: u64,
    /// Compressed size limit for the site stylesheet.
    pub css_budget_kb: u64,
    /// Compressed size limit for the site script.
    pub js_budget_kb: u64,
    /// Compressed size limit for KaTeX's stylesheet.
    pub katex_css_budget_kb: u64,
    /// Size limit for one vendored KaTeX font file.
    pub katex_font_budget_kb: u64,
    /// Combined size limit for all vendored KaTeX font files.
    pub katex_fonts_total_budget_kb: u64,
    /// Ceiling for SVG files before the build suggests an embedded photo.
    pub svg_budget_kb: u64,
    /// Raster images wider than this are resized down at build time.
    pub max_image_width: u32,
    /// Raw size ceiling for `search-index.json`.
    pub search_index_budget_kb: u64,
    /// Link used in the footer for the source repository.
    pub source_url: String,
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            base_url: "https://example.org".to_owned(),
            site_name: "JMC Academics".to_owned(),
            math_engine: "katex".to_owned(),
            page_budget_kb: 100,
            image_budget_kb: 200,
            css_budget_kb: 30,
            js_budget_kb: 30,
            katex_css_budget_kb: 30,
            katex_font_budget_kb: 30,
            katex_fonts_total_budget_kb: 300,
            svg_budget_kb: 110,
            max_image_width: 1600,
            search_index_budget_kb: 100,
            source_url: "https://github.com/KizioTech/jmc-academics".to_owned(),
        }
    }
}

impl SiteConfig {
    /// Loads `<content_root>/jmc.toml` when present, otherwise the defaults.
    pub fn load(content_root: &Path) -> Result<Self, String> {
        let path = content_root.join("jmc.toml");
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&path)
            .map_err(|err| format!("could not read {}: {err}", path.display()))?;
        let config: Self =
            toml::from_str(&raw).map_err(|err| format!("invalid {}: {err}", path.display()))?;
        if config.base_url.trim().is_empty() {
            return Err(format!(
                "invalid {}: base_url must not be empty",
                path.display()
            ));
        }
        Ok(config)
    }

    /// Joins a site path (starting with `/`) onto the configured base URL.
    pub fn absolute_url(&self, path: &str) -> String {
        format!("{}{}", self.base_url.trim_end_matches('/'), path)
    }

    /// Returns the configured math engine for build-time rendering.
    pub fn math_engine_config(&self) -> Result<MathEngineConfig, String> {
        match self.math_engine.as_str() {
            "katex" => Ok(MathEngineConfig::katex_node()),
            "mathjax" => Ok(MathEngineConfig::mathjax_node()),
            other => Err(format!(
                "invalid math_engine '{other}' in jmc.toml (expected 'katex' or 'mathjax')"
            )),
        }
    }
}
