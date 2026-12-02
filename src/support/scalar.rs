use std::collections::BTreeMap;

use laravel::prelude::*;
use laravel::view::Html;
use serde::Serialize;

pub const DEFAULT_VERSION: &str = "1.76.0";
pub const DEFAULT_CDN: &str = "https://cdn.jsdelivr.net/npm/@scalar/api-reference@1.76.0/dist/browser/standalone.js";
pub const DEFAULT_SRI: &str = "sha384-oH1C0RwqcwbVXkC+r8A+4qRoyEUQdtxAzOwumkxZtQBBcsy61FOoPt7B50OVJYYQ";

pub fn cdn_url(version: &str) -> String {
    format!("https://cdn.jsdelivr.net/npm/@scalar/api-reference@{version}/dist/browser/standalone.js")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub enum Theme {
    #[default]
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "alternate")]
    Alternate,
    #[serde(rename = "moon")]
    Moon,
    #[serde(rename = "purple")]
    Purple,
    #[serde(rename = "solarized")]
    Solarized,
    #[serde(rename = "bluePlanet")]
    BluePlanet,
    #[serde(rename = "deepSpace")]
    DeepSpace,
    #[serde(rename = "saturn")]
    Saturn,
    #[serde(rename = "kepler")]
    Kepler,
    #[serde(rename = "elysiajs")]
    ElysiaJs,
    #[serde(rename = "fastify")]
    Fastify,
    #[serde(rename = "mars")]
    Mars,
    #[serde(rename = "laserwave")]
    Laserwave,
    #[serde(rename = "none")]
    None,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Layout {
    #[default]
    Modern,
    Classic,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Csp {
    #[default]
    Default,
    Disabled,
    Custom(String),
}

#[derive(Clone, Debug, Default)]
pub struct ScalarConfig {
    pub title: Option<String>,
    pub spec_url: Option<String>,
    pub theme: Theme,
    pub layout: Layout,
    pub dark_mode: Option<bool>,
    pub show_sidebar: Option<bool>,
    pub proxy_url: Option<String>,
    pub custom_css: Option<String>,
    pub search_hot_key: Option<String>,
    pub metadata: BTreeMap<String, String>,
    pub script_url: Option<String>,
    pub sri: Option<String>,
    pub csp: Csp,
    pub csp_report_only: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScalarOptions<'a> {
    theme: Theme,
    layout: Layout,
    #[serde(skip_serializing_if = "Option::is_none")]
    proxy_url: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    dark_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    show_sidebar: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    search_hot_key: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    custom_css: Option<&'a str>,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    metadata: &'a BTreeMap<String, String>,
}

pub fn render_html(config: &ScalarConfig) -> Result<String, serde_json::Error> {
    let title = non_empty(config.title.as_deref()).unwrap_or("API Reference");
    let spec_url = non_empty(config.spec_url.as_deref()).unwrap_or("/openapi.json");

    let options = ScalarOptions {
        theme: config.theme,
        layout: config.layout,
        proxy_url: non_empty(config.proxy_url.as_deref()),
        dark_mode: config.dark_mode,
        show_sidebar: config.show_sidebar,
        search_hot_key: non_empty(config.search_hot_key.as_deref()),
        custom_css: non_empty(config.custom_css.as_deref()),
        metadata: &config.metadata,
    };
    let options_json = serde_json::to_string(&options)?;

    // The default script is always paired with its own SRI hash; a custom SRI only makes sense
    // together with a custom script URL (otherwise the browser would block the default bundle).
    let (script_url, sri) = match non_empty(config.script_url.as_deref()) {
        Some(custom_url) => (custom_url, non_empty(config.sri.as_deref())),
        None => (DEFAULT_CDN, Some(DEFAULT_SRI)),
    };

    let integrity_attr = match sri {
        Some(hash) => format!(
            "\n      integrity=\"{}\"\n      crossorigin=\"anonymous\"",
            escape_html(hash)
        ),
        None => String::new(),
    };

    Ok(format!(
        r#"<!doctype html>
<html lang="en">
  <head>
    <title>{title}</title>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <link rel="icon" type="image/svg+xml" href="https://scalar.com/favicon.svg" />
    <style>
      body {{
        margin: 0;
        padding: 0;
        min-height: 100vh;
      }}
    </style>
  </head>
  <body>
    <script
      id="api-reference"
      data-url="{spec_url}"
      data-configuration='{options_json}'
      src="{script_url}"{integrity_attr}>
    </script>
  </body>
</html>"#,
        title = escape_html(title),
        spec_url = escape_html(spec_url),
        options_json = escape_html(&options_json),
        script_url = escape_html(script_url),
        integrity_attr = integrity_attr,
    ))
}

pub fn content_security_policy(script_url: Option<&str>) -> String {
    let url = non_empty(script_url).unwrap_or(DEFAULT_CDN);
    let mut script_src = String::from("'self'");
    if let Some(origin) = extract_origin(url) {
        script_src.push(' ');
        script_src.push_str(&origin);
    }

    format!(
        "default-src 'self'; script-src {script_src}; style-src 'self' 'unsafe-inline'; img-src 'self' data: https:; font-src 'self' data: https://fonts.scalar.com; connect-src 'self' https://proxy.scalar.com; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'"
    )
}

pub fn response(config: &ScalarConfig) -> laravel::Result<Response> {
    let html = render_html(config).context("failed to render api docs")?;

    let mut res = Html::raw(html).with_headers([
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "no-referrer"),
    ]);

    let csp_value = match &config.csp {
        Csp::Default => Some(content_security_policy(config.script_url.as_deref())),
        Csp::Disabled => None,
        Csp::Custom(policy) => Some(policy.clone()),
    };

    if let Some(policy) = csp_value {
        let header_name = if config.csp_report_only {
            "content-security-policy-report-only"
        } else {
            "content-security-policy"
        };
        res = res.with_header(header_name, policy);
    }

    Ok(res)
}

fn non_empty(value: Option<&str>) -> Option<&str> {
    value.filter(|s| !s.is_empty())
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '\'' => out.push_str("&#39;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&#34;"),
            _ => out.push(ch),
        }
    }
    out
}

fn extract_origin(raw_url: &str) -> Option<String> {
    let (scheme, rest) = raw_url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return None;
    }

    let authority = rest.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }

    Some(format!("{}://{}", scheme.to_ascii_lowercase(), authority))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_html_escapes_values() {
        let out = render_html(&ScalarConfig {
            title: Some("</title><script>alert(1)</script>".to_owned()),
            spec_url: Some(r#"/x"><script>alert(2)</script>"#.to_owned()),
            custom_css: Some("body{content:'x'} ' onload='alert(3)".to_owned()),
            ..Default::default()
        })
        .unwrap();

        for bad in ["<script>alert(1)", r#""><script>alert(2)"#, "' onload='alert(3)"] {
            assert!(!out.contains(bad), "unescaped value in HTML: {bad}");
        }
    }

    #[test]
    fn render_html_defaults() {
        let out = render_html(&ScalarConfig::default()).unwrap();

        assert!(out.contains(DEFAULT_CDN));
        assert!(out.contains(r#"data-url="/openapi.json""#));
        assert!(out.contains(&format!(r#"integrity="{DEFAULT_SRI}""#)));
        assert!(out.contains(r#"crossorigin="anonymous""#));
        assert!(out.contains("&#34;theme&#34;:&#34;default&#34;"));
        assert!(out.contains("&#34;layout&#34;:&#34;modern&#34;"));
    }

    #[test]
    fn render_html_custom_script_and_sri() {
        let without_sri = render_html(&ScalarConfig {
            spec_url: Some("/openapi.json".to_owned()),
            script_url: Some("/static/scalar.js".to_owned()),
            ..Default::default()
        })
        .unwrap();

        assert!(without_sri.contains(r#"src="/static/scalar.js""#));
        assert!(!without_sri.contains("integrity="));

        let with_sri = render_html(&ScalarConfig {
            spec_url: Some("/openapi.json".to_owned()),
            script_url: Some("https://custom.cdn/scalar.js".to_owned()),
            sri: Some("sha384-customhash123".to_owned()),
            ..Default::default()
        })
        .unwrap();

        assert!(with_sri.contains(r#"src="https://custom.cdn/scalar.js""#));
        assert!(with_sri.contains(r#"integrity="sha384-customhash123""#));
    }

    #[test]
    fn render_html_sri_without_script_url_is_ignored() {
        let out = render_html(&ScalarConfig {
            spec_url: Some("/openapi.json".to_owned()),
            sri: Some("sha384-wronghash".to_owned()),
            ..Default::default()
        })
        .unwrap();

        assert!(!out.contains("wronghash"));
        assert!(out.contains(&format!(r#"integrity="{DEFAULT_SRI}""#)));
    }

    #[test]
    fn constants_consistency() {
        assert_eq!(DEFAULT_CDN, cdn_url(DEFAULT_VERSION));
        assert!(DEFAULT_SRI.starts_with("sha384-"));
        assert!(DEFAULT_SRI.len() > "sha384-".len());
    }

    #[test]
    fn content_security_policy_includes_script_origin() {
        let default_csp = content_security_policy(None);
        assert!(default_csp.contains("script-src 'self' https://cdn.jsdelivr.net;"));

        let local_csp = content_security_policy(Some("/static/scalar.js"));
        assert!(local_csp.contains("script-src 'self';"));
    }
}
