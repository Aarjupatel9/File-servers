<?php
require __DIR__ . '/common.php';

$root = realpath(UPLOAD_DIR);
$relative = isset($_GET['path']) ? (string) $_GET['path'] : '';
// Reject hidden files and ".." segments
if (strpos($relative, "\0") !== false || preg_match('#(^|[/\\\\])\.#', $relative)) {
    http_response_code(404);
    exit('Not found');
}
$target = realpath("$root/$relative");
if ($target === false || ($target !== $root && strpos($target, $root . DIRECTORY_SEPARATOR) !== 0)) {
    http_response_code(404);
    exit('Not found');
}

if (is_file($target)) {
    header('Content-Type: application/octet-stream');
    header("Content-Disposition: attachment; filename*=UTF-8''" . rawurlencode(basename($target)));
    header('Content-Length: ' . filesize($target));
    header('X-Content-Type-Options: nosniff');
    while (ob_get_level()) ob_end_clean();
    readfile($target);
    exit;
}

page_head('Available Files');
echo '<h1>Available Files</h1><section class="card"><ul class="files">';
foreach (scandir($target) as $name) {
    if ($name[0] === '.') continue;
    $link = ltrim("$relative/$name", '/');
    $label = $name . (is_dir("$target/$name") ? '/' : '');
    echo '<li><a href="download.php?path=' . rawurlencode($link) . '">' . htmlspecialchars($label) . '</a></li>';
}
echo '</ul></section>';
