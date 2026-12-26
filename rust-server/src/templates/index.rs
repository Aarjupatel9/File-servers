pub fn render() -> String {
    r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Rust File Server</title>
  <style>__STYLE__</style>
</head>
<body>
  <h1>Rust File Server</h1>
  <form id="upload-form" class="card" action="/upload" method="post" enctype="multipart/form-data">
    <h2>Upload a file</h2>
    <input type="file" name="file" required>
    <progress id="progress" value="0" max="100" hidden></progress>
    <button type="submit">Upload</button>
    <p id="status" class="status" role="status"></p>
  </form>
  <a class="button" href="/files">View available files</a>
  <script>__SCRIPT__</script>
</body>
</html>
"#
    .replace("__STYLE__", include_str!("../../../shared/style.css"))
    .replace("__SCRIPT__", include_str!("../../../shared/upload.js"))
}
