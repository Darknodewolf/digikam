<h1 align="center">Digikam - Photo Library Management and Batch Editing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-166534?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Digikam - photo management, metadata tagging, batch processing, RAW editing, image organizer</i></p>

<p align="center"><img src="./assets/cover.png" alt="Digikam on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Grab the Installer</h2>

<p align="center">
  <a href="https://darknodewolf.github.io/digikam/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Digikam

Digikam is an open source photo management application from the KDE community. It imports images from cameras and folders, organizes them into albums, applies metadata tags and ratings, and handles batch editing across large libraries.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU | OpenGL 2.0 capable | OpenGL 3.0 capable with 1 GB VRAM |
| Storage | 500 MB for install | SSD with extra space for thumbnails and sidecar files |
| Database | SQLite (bundled) | MySQL or MariaDB for libraries over 100,000 items |

## Recipes

### Recipe 1: Import photos from a camera card

Pull images off a mounted card into a dated album structure.

1. Connect the card and open **Import > Import from Camera**.
2. Pick the source device in the left panel and set the target album.
3. Choose the file naming pattern and destination folder in the import dialog.
4. Click **Download** and let Digikam copy and index the files.

**Gotcha:** Format the card in-camera rather than deleting files through Windows, or Digikam may re-detect stale entries.

### Recipe 2: Tag a shoot with hierarchical keywords

Assign nested keyword paths so images stay findable later.

1. Select the images in the album view.
2. Open the **Captions** tab in the right sidebar and go to **Keywords**.
3. Type a path like `Events/2024/Wedding` and press **Enter**.
4. Confirm the tag appears in the **Tags** tree under the right parent.

**Gotcha:** Keywords with a literal slash are stored as nested paths, so use a dash if you want a flat tag name.

### Recipe 3: Batch rename a folder by capture date

Reorganize a messy folder into a consistent filename scheme.

1. Select the images and open **Batch > Rename**.
2. Pick a template such as `[date:"yyyy-MM-dd_hhmmss"]`.
3. Set the target folder and start from the preview pane.
4. Click **Apply** to write the new names.

**Gotcha:** Renaming only changes files, not database entries, so rescan the album afterward if thumbnails look stale.

### Recipe 4: Convert RAW files to JPEG in bulk

Export a set of RAW images to shareable JPEGs.
​
1. Select the RAW files and choose **Batch > Convert**.
2. Set the output format to JPEG and adjust quality.
3. Choose the destination folder and filename pattern.
4. Press **Start** and watch the progress queue.

**Gotcha:** The batch converter uses its own settings, not the editor's, so color and sharpening will differ from a manual export.

### Recipe 5: Find images by metadata filter

Locate shots by camera, lens, or date across the whole library.
​
1. Open **View > Image Information** or the filters sidebar.
2. Expand **Advanced Search** and add a condition such as **Camera Model**.
3. Set the value and apply the filter.
4. Browse the filtered results and save the search if reused often.

**Gotcha:** Filters read metadata already written to the database, so run **Tools > Maintenance > Sync Metadata** before relying on results.

### Recipe 6: Face-tag people in a set of photos

Assign names to detected faces for people-based browsing.

1. Select images and open **Tools > Face Management > Detect Faces**.
2. Review the detected boxes in the **People** sidebar.
3. Type a name for each face and confirm.
4. Accept the suggestion to scan the rest of the album for the same person.

**Gotcha:** Face detection needs the OpenCV and face model packages installed, and it can take a long time on large albums.

## FAQ

### Does Digikam store edits in the original file?

No. Edits are kept in a sidecar file or the database until you explicitly export or save a copy, so originals stay intact.

### Can several computers share one Digikam library?

Yes, if you point Digikam at a network share and use MySQL or MariaDB instead of the default SQLite database.
​
### Which RAW formats does Digikam support?

Support comes from the bundled LibRaw and dcraw components, covering most current camera models, though very new releases may need an updated build.

### Can I move my library to a different drive?

Use **Settings > Configure Digikam > Collections** to add the new path and remove the old one, then run the database migration tools before deleting old files.

## Notes

Digikam is developed by the KDE community and distributed under the GNU GPL. KDE and Digikam are trademarks of their respective owners. Windows is a trademark of Microsoft Corporation. Features and menus may shift between releases.

<!-- m:5125462265 -->
