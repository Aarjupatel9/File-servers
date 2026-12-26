const express = require('express');
const multer = require('multer');
const crypto = require('crypto');
const path = require('path');
const fs = require('fs');
const os = require('os');

const app = express();
const PORT = Number(process.env.SERVER_PORT) || 3030;
// One upload folder shared by every server in this project
const UPLOAD_DIR = path.resolve(process.env.UPLOAD_DIR || path.join(__dirname, '..', 'uploads'));
const MAX_UPLOAD_SIZE = Number(process.env.MAX_UPLOAD_SIZE) || 20 * 1024 * 1024 * 1024; // 20 GB

fs.mkdirSync(UPLOAD_DIR, { recursive: true });

const readShared = (name) => fs.readFileSync(path.join(__dirname, '..', 'shared', name), 'utf8');
const STYLE = readShared('style.css');
const SCRIPT = readShared('upload.js');

// Function to get the local IP address
function getLocalIp() {
  const interfaces = os.networkInterfaces();
  for (const iface of Object.values(interfaces)) {
    for (const details of iface) {
      if (details.family === 'IPv4' && !details.internal) {
        return details.address;
      }
    }
  }
  return 'localhost';
}

const escapeHtml = (text) =>
  text.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

// Strip folders, characters Windows rejects, and leading dots (hidden files)
const sanitizeName = (name) =>
  path.basename(name.replace(/\\/g, '/'))
    .replace(/[<>:"|?*\x00-\x1f]/g, '')
    .replace(/^\.+/, '')
    .replace(/[. ]+$/, '');

// Move a finished upload to a free name. The 'wx' flag claims the name atomically.
function publish(tempPath, name) {
  const ext = path.extname(name);
  const base = path.basename(name, ext);
  for (let count = 0; ; count++) {
    const candidate = count ? `${base} (${count})${ext}` : name;
    const target = path.join(UPLOAD_DIR, candidate);
    try {
      fs.closeSync(fs.openSync(target, 'wx'));
    } catch (err) {
      if (err.code === 'EEXIST') continue;
      throw err;
    }
    fs.renameSync(tempPath, target);
    return candidate;
  }
}

// Uploads are written to a hidden temporary file until they complete
const upload = multer({
  storage: multer.diskStorage({
    destination: UPLOAD_DIR,
    filename: (req, file, cb) => cb(null, `.upload-${crypto.randomUUID()}.part`),
  }),
  limits: { fileSize: MAX_UPLOAD_SIZE },
  defParamCharset: 'utf8', // keep non-English filenames intact
});

// Serve the upload form
app.get('/', (req, res) => {
  const fileList = fs.readdirSync(UPLOAD_DIR, { withFileTypes: true })
    .filter((entry) => entry.isFile() && !entry.name.startsWith('.'))
    .map((entry) => entry.name)
    .sort()
    .map((name) => `<li><a href="/download/${encodeURIComponent(name)}">${escapeHtml(name)}</a></li>`)
    .join('');

  res.send(`<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>File Transfer Server</title>
  <style>${STYLE}</style>
</head>
<body>
  <h1>File Transfer Server</h1>
  <form id="upload-form" class="card" action="/upload" method="post" enctype="multipart/form-data">
    <h2>Upload a file</h2>
    <input type="file" name="file" required>
    <progress id="progress" value="0" max="100" hidden></progress>
    <button type="submit">Upload</button>
    <p id="status" class="status" role="status"></p>
  </form>
  <section class="card">
    <h2>Available Files</h2>
    <ul class="files">${fileList || '<li class="empty">No files uploaded yet.</li>'}</ul>
  </section>
  <script>${SCRIPT}</script>
</body>
</html>`);
});

// Handle file upload
app.post('/upload', upload.single('file'), (req, res) => {
  if (!req.file) {
    return res.status(400).send('No file uploaded.');
  }
  const name = sanitizeName(req.file.originalname);
  if (!name) {
    fs.rmSync(req.file.path, { force: true });
    return res.status(400).send('Invalid filename.');
  }
  const saved = publish(req.file.path, name);
  console.log(`Uploaded ${saved} (${req.file.size} bytes)`);
  res.type('text').send(`File uploaded successfully: ${saved}`);
});

// Handle file download. Only plain filenames inside the upload folder are served.
app.get('/download/:filename', (req, res) => {
  const name = req.params.filename;
  if (name !== path.basename(name) || name.includes('\\') || name.startsWith('.')) {
    return res.status(404).send('File not found');
  }
  res.download(name, name, { root: UPLOAD_DIR }, (err) => {
    if (err && !res.headersSent) res.status(404).send('File not found');
  });
});

app.use((err, req, res, next) => {
  console.error(err.message);
  if (res.headersSent) return next(err);
  if (err.code === 'LIMIT_FILE_SIZE') return res.status(413).send('File is too large.');
  res.status(500).send('Server error');
});

// Start the server
const server = app.listen(PORT, () => {
  console.log(`Server is running on http://${getLocalIp()}:${PORT}`);
  console.log(`Or access via http://localhost:${PORT}`);
  console.log(`Upload directory: ${UPLOAD_DIR}`);
});
// Node's default aborts any request after 5 minutes, which cuts off large uploads
server.requestTimeout = 0;
