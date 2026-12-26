pub fn render(files: Vec<String>) -> String {
    let mut html = String::from(r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Available Files</title>
  <style>__STYLE__</style>
</head>
<body>
  <h1>Available Files</h1>
  <section class="card">
  <ul class="files">
"#)
    .replace("__STYLE__", include_str!("../../../shared/style.css"));

    if files.is_empty() {
        html.push_str(r#"<li class="empty">No files uploaded yet.</li>"#);
    } else {
        for file in files {
            html.push_str(&format!(
                r#"<li><a href="/download/{}" download>{}</a></li>"#,
                encode_url(&file), escape_html(&file)
            ));
        }
    }

    html.push_str(r#"
  </ul>
  </section>
  <a class="button" href="/">Back to Upload</a>
</body>
</html>"#);

    html
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Percent-encodes everything except unreserved URL characters
fn encode_url(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{:02X}", b),
        })
        .collect()
}
