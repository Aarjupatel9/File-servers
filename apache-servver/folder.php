<?php
require __DIR__ . '/common.php';
page_head('Folder Upload');

if (isset($_POST['upload'])) {
    $foldername = clean_name($_POST['foldername']);
    if ($foldername != "") {
        $dir = UPLOAD_DIR . '/' . $foldername;
        if (!is_dir($dir)) mkdir($dir);
        foreach ($_FILES['files']['name'] as $i => $name) {
            $name = clean_name($name);
            if ($name != "") {
                move_uploaded_file($_FILES['files']['tmp_name'][$i], free_path($dir, $name));
            }
        }
        echo "Folder is successfully uploaded";
    } else
        echo "Upload folder name is empty";
}
