<?php
// Upload folder shared by every server in this project. It is outside the web root on purpose,
// so an uploaded script can never be executed; files are only streamed by download.php.
define('UPLOAD_DIR', dirname(__DIR__) . '/uploads');
if (!is_dir(UPLOAD_DIR)) mkdir(UPLOAD_DIR);

// A single safe path segment, or '' if nothing usable is left
function clean_name($name)
{
    $name = basename(str_replace('\\', '/', (string) $name));
    $name = preg_replace('/[<>:"|?*\x00-\x1f]/', '', $name);
    return rtrim(ltrim($name, '.'), '. ');
}

// A path in $dir that does not exist yet
function free_path($dir, $name)
{
    $info = pathinfo($name);
    $ext = isset($info['extension']) ? '.' . $info['extension'] : '';
    $path = "$dir/$name";
    for ($i = 1; file_exists($path); $i++) {
        $path = "$dir/{$info['filename']} ($i)$ext";
    }
    return $path;
}

// Head shared by the pages PHP generates
function page_head($title)
{
    header('Content-Type: text/html; charset=utf-8');
    echo '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">'
        . '<meta name="viewport" content="width=device-width, initial-scale=1">'
        . '<title>' . htmlspecialchars($title) . '</title>'
        . '<link rel="stylesheet" href="style.php"></head><body>'
        . '<p><a href="index.html">&larr; Home</a></p>';
}
