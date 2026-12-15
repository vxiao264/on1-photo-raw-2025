<h1 align="center">On1 Photo Raw 2025 - RAW Editing and Layer Compositing on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-2563eb?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>On1 Photo Raw 2025 - RAW processing, AI masking, layer compositing, Windows photo editor</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="On1 Photo Raw 2025 on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">Run the Setup</h2>

<p align="center">
  <a href="https://vxiao264.github.io/on1-photo-raw-2025/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added AI Color Match in the Effects pane, which maps the color grade of a reference photo onto the active layer.
* Fixed a crash when opening .CR3 files with embedded HDR gain maps from the Compare view.
* Improved brush mask performance by roughly 40 percent on 45 megapixel RAF and NEF files.
* Removed the legacy Perfect Effects plug-in bridge from the File > Plug-in submenu.
* Updated the bundled camera profile database to include bodies released after the initial 2025 build.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2025.5 | 2026-02-18 | AI Color Match, CR3 crash fix, faster brush masks |
| 2025.4 | 2026-01-21 | New camera profiles, DNG export tone map fix, faster catalog rebuild |
| 2025.3 | 2025-12-09 | GenAI Erase refinements, Layers pane drag reorder, JPEG XL read support |
| 2025.2 | 2025-11-04 | Lens correction database update, better noise handling at ISO 6400, UI scaling fix |
| 2025.1 | 2025-10-14 | First 2025 release, reworked masking workspace, faster RAW decode |

## Core features

* Non-destructive RAW editing with sidecar-free storage of edits inside the catalog.
* AI powered masking for subjects, sky, people, and objects, with mask refinement brushes.
* Layer based compositing with blend modes, layer masks, and per-layer opacity.
* Built-in file browser with keyword, rating, and color label filtering.
* HDR merge and panoramic stitch tools producing 32-bit floating point results.
* High bit depth (16-bit) TIFF, PSD, and DNG export with soft proofing.
* Tethered capture support for select Canon and Nikon bodies.
* Batch processing queue driven by saved presets and edit stacks.

## Migration from previous versions
​
Version 2025 moves edit data into a rewritten catalog format and relocates preset and mask storage under `%APPDATA%\ON1\PhotoRaw2025`. Older catalogs from the 2024 line are read but not opened in place, and the legacy plug-in bridge into Photoshop and Lightroom has been removed. Camera profiles that shipped with 2024 are replaced by the bundled database, so re-check custom profiles before editing.

Back up your existing catalog folder and export any custom presets before upgrading. Start the installer, let it convert the 2024 catalog into a copy on first launch, then re-point your preset directory from Preferences > Files. Keep the original catalog until you have verified that ratings, keywords, and masks transferred correctly.

## FAQ

### Does the catalog conversion change my original RAW files?
No. Conversion only reads the source files and writes a new catalog alongside them. Originals stay untouched, so you can keep editing them in the 2024 build if you need to.
​
### Can I run the 2024 and 2025 versions side by side?
Yes, but they use separate catalogs and separate preset folders. Point each version at its own directory so preset edits made in one build do not overwrite the other.

### Why did my Photoshop plug-in entry disappear?
The legacy plug-in bridge was removed in 2025.5. Use the Export to PSD option in the File menu, then open the resulting layered file in Photoshop for round-trip work.

### Which RAW formats does 2025.5 decode?
It decodes CR3, CR2, NEF, ARW, RAF, ORF, RW2, DNG, and JPEG XL, plus standard TIFF and JPEG. Support for newer camera bodies arrives through the profile database updated in each point release.

## Notes

On1, Photo Raw, and related marks are trademarks of ON1, Inc. Camera and file format names referenced here belong to their respective owners. Version numbers and release dates shown reflect the 2025 release line on Windows.

<!-- m:1daa0a300c -->

