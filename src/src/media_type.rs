use std::path::Path;

const UNKNOWN: &str = "application/octet-stream";
const PLAIN_TEXT_EXTENSIONS: &[&str] = &[
    "txt", "text", "tex", "rst", "log", "json", "yaml", "yml", "toml", "xml", "ini", "py", "ipynb",
    "js", "mjs", "jsx", "ts", "mts", "tsx", "css", "c", "h", "cc", "cpp", "hpp", "cs", "java",
    "kt", "go", "rs", "rb", "php", "swift", "r", "jl", "m", "sql", "sh", "bat", "lua", "pl", "hs",
    "scala", "dart", "asm", "s", "v", "vhd",
];

pub fn extension(name: &str) -> String {
    Path::new(name)
        .extension()
        .map_or_default(|extension| extension.to_string_lossy().to_lowercase())
}

pub fn of_file(name: &str, declared: &str, content: &[u8]) -> String {
    if content.starts_with(b"%PDF-") {
        return "application/pdf".to_owned();
    }
    let extension = extension(name);
    match extension.as_str() {
        "pdf" => "application/pdf",
        "html" | "htm" => "text/html",
        "md" | "markdown" => "text/markdown",
        "csv" => "text/csv",
        other if PLAIN_TEXT_EXTENSIONS.contains(&other) => "text/plain",
        _ if declared.is_empty() => UNKNOWN,
        _ => declared,
    }
    .to_owned()
}

pub fn of_download(
    path: &str,
    declared: Option<&str>,
    charset: Option<&str>,
    content: &[u8],
) -> String {
    let is_generic = |declared: &str| {
        matches!(
            declared,
            UNKNOWN
                | "binary/octet-stream"
                | "application/force-download"
                | "application/x-download"
        )
    };
    let media_type = match declared {
        Some(declared) if !is_generic(declared) && !content.starts_with(b"%PDF-") => {
            declared.to_owned()
        }
        _ => of_file(path, "", content),
    };
    match charset {
        Some(charset) => format!("{media_type};charset={charset}"),
        None => media_type,
    }
}
