// Upload with progress for the Node and Rust pages
const form = document.getElementById('upload-form');
const progress = document.getElementById('progress');
const status = document.getElementById('status');
const button = form.querySelector('button');

form.addEventListener('submit', (event) => {
  event.preventDefault();
  const data = new FormData(form); // read before disabling anything
  const xhr = new XMLHttpRequest();

  const finish = (message) => {
    status.textContent = message;
    button.disabled = false;
    progress.hidden = true;
  };

  xhr.upload.addEventListener('progress', (e) => {
    if (!e.lengthComputable) return;
    progress.value = (e.loaded / e.total) * 100;
    status.textContent = `Uploading… ${Math.round(progress.value)}%`;
  });
  xhr.addEventListener('load', () => {
    if (xhr.status !== 200) return finish('Upload failed: ' + xhr.responseText);
    finish('File uploaded successfully.');
    form.reset();
    if (document.querySelector('ul.files')) location.reload();
  });
  xhr.addEventListener('error', () => finish('Upload failed. Check your connection.'));

  button.disabled = true;
  progress.hidden = false;
  progress.value = 0;
  status.textContent = 'Uploading…';
  xhr.open('POST', '/upload');
  xhr.send(data);
});
