use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn title_for(filename: &str) -> Option<&str> {
    match filename {
        "01-containers.md" => Some("Container Operations"),
        "02-images.md" => Some("Image Operations"),
        "03-pods.md" => Some("Pod Operations"),
        "04-networks-volumes-secrets.md" => Some("Networks, Volumes, Secrets"),
        "05-system-manifests-events.md" => Some("System, Manifests, Events"),
        "06-client-utilities.md" => Some("Client, Utilities & Patterns"),
        _ => None,
    }
}

pub fn render_file(md_file: &Path, kicker: Option<&str>) -> Result<String, String> {
    let md = fs::read_to_string(md_file)
        .map_err(|e| format!("Failed to read {}: {}", md_file.display(), e))?;

    let filename = md_file.file_name().and_then(|s| s.to_str()).unwrap_or("");

    let (doc_title, body_md) = crate::parser::markdown::split_title(&md);
    let title = doc_title.clone().unwrap_or_else(|| {
        title_for(filename)
            .map(|t| t.to_string())
            .unwrap_or_else(|| {
                md_file
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Untitled")
                    .to_string()
            })
    });

    let lede = crate::parser::markdown::extract_lede(&md).unwrap_or_default();

    let mut used_ids = HashSet::new();
    if let Some(title_text) = &doc_title {
        used_ids.insert(crate::parser::markdown::heading_anchor(title_text));
    }
    let body_html = crate::parser::markdown::md_to_html_with_used_ids(&body_md, &mut used_ids);
    Ok(crate::html::builder::build_page(
        &title,
        doc_title.as_deref(),
        &lede,
        &body_html,
        kicker,
    ))
}

pub fn convert_file(md_file: &Path, kicker: Option<&str>) -> Result<(), String> {
    let page = render_file(md_file, kicker)?;

    let out_file = md_file.with_extension("html");
    fs::write(&out_file, page)
        .map_err(|e| format!("Failed to write {}: {}", out_file.display(), e))?;

    let out_name = out_file
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("unknown");
    crate::out!("  {}  ->  {}", out_name, out_file.display());

    Ok(())
}
