<?php
require __DIR__ . '/common.php';
page_head('Upload');

$allowedExts = array("jpg", "jpeg", "gif", "png", "mp4", "mkv");
$extension = pathinfo($_FILES['file']['name'], PATHINFO_EXTENSION);

if ((($_FILES["file"]["type"] == "image/pjpeg")
        || ($_FILES["file"]["type"] == "image/gif")
        || ($_FILES["file"]["type"] == "video/mp4")
        || ($_FILES["file"]["type"] == "video/x-matroska")
        || ($_FILES["file"]["type"] == "image/jpeg"))
    && ($_FILES["file"]["size"] < 900000000000000)
    && in_array($extension, $allowedExts)
) {
    if ($_FILES["file"]["error"] > 0) {
        echo "Return Code: " . $_FILES["file"]["error"] . "<br />";
    } else {
        echo "Upload: " . htmlspecialchars($_FILES["file"]["name"]) . "<br />";
        echo "Type: " . htmlspecialchars($_FILES["file"]["type"]) . "<br />";
        echo "Size: " . ($_FILES["file"]["size"] / 1024) . " Kb<br />";
        echo "Temp file: " . $_FILES["file"]["tmp_name"] . "<br />";

        $name = clean_name($_FILES["file"]["name"]);
        $target = free_path(UPLOAD_DIR, $name);
        if ($name != "" && move_uploaded_file($_FILES["file"]["tmp_name"], $target)) {
            echo "Stored as : " . htmlspecialchars(basename($target));
        } else {
            echo "Could not store the file";
        }
    }
} else {
    echo "File type : " . htmlspecialchars($_FILES["file"]["type"]) . "<br>";
    echo "Invalid file" . "<br>";
    echo "Extention in the file is : " . htmlspecialchars($extension) . "<br>";
    echo "size of the file is " .  $_FILES["file"]["size"] . "<br>";
}
