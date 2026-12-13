<h1 align="center">Mylio - Photo Library Sync and Organizer on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-44cc11?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-2b8a3e?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Mylio - photo management, face tagging, library sync</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mylio on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Windows 10/11 Download</h2>

<p align="center">
  <a href="https://carolynkuznetsov.github.io/mylio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mylio

Mylio is a photo management application from Mylio that keeps a single library synced across desktops, phones, tablets, and external drives, with face tagging and calendar-based browsing built in. It is aimed at photographers and families organizing large photo collections.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| Network | Internet connection for account and device sync | Wired or stable Wi-Fi for large syncs |
| Storage | 500 MB for the app plus room for the library cache | SSD with free space equal to your original photo set |
| Library | Internal drive as the primary Mylio folder | Dedicated drive and a second device as a vault |

## Recipes

### Recipe 1: Add an existing photo folder to your Mylio library

Bring a folder already on disk into Mylio without moving the originals.

1. Open Mylio and click **Add Folder** in the left source panel.
2. Browse to the folder, select it, and confirm the source type as **Linked Folder**.
3. Leave **Copy files into library** unchecked so originals stay in place.
4. Click **Add** and let Mylio scan and index the media.

**Gotcha:** Unchecking the copy option keeps files where they are, so moving or renaming that folder outside Mylio breaks the links.

### Recipe 2: Sync your library to a phone or tablet

Push full-resolution photos to a second device on your account.

1. Install Mylio on the phone or tablet and sign in with the same account.
2. On the Windows machine, open **Sync** and select the new device.
3. Choose which folders and quality to sync, then apply the selection.
4. Keep both devices online until the transfer indicator finishes.

**Gotcha:** Sync only runs while Mylio is open on at least one device, so closing the app mid-transfer pauses it.

### Recipe 3: Tag faces and merge duplicate people

Name the people Mylio detects and clean up duplicate face clusters.

1. Open the **People** view and click an unnamed face group.
2. Type the person's name and press Enter to confirm the tag.
3. Select the new person, then drag any mistaken duplicate group onto the correct portrait.
4. Use **Confirm** on suggested faces to improve future matching.

**Gotcha:** Dragging a duplicate into a person merges the faces permanently, so review the sample thumbnails before confirming.

### Recipe 4: Browse photos by calendar date

Jump to a specific day, month, or event using the calendar view.

1. Click the **Calendar** icon in the top toolbar.
2. Zoom out to the year, then click a month to drill into it.
3. Click a day to see every photo captured that date.
4. Use the date range filter to narrow a multi-day trip.

**Gotcha:** Calendar placement relies on capture date metadata, so photos with a missing EXIF date fall back to file creation time and may land on the wrong day.

### Recipe 5: Create a vault for backup on an external drive

Turn an external drive into a full-resolution backup copy of the library.

1. Connect the external drive and open **Devices** in Mylio.
2. Click **Add Device** and choose the connected drive.
3. Set the device type to **Vault** and pick the folders to protect.
4. Leave the drive connected until the vault status shows fully synced.

**Gotcha:** A vault needs enough free space for originals at full resolution, and a full drive silently stops accepting new files.

### Recipe 6: Export selected photos as JPEGs

Send chosen photos out of the library at a shareable size.

1. Select the photos in any view and right-click the selection.
2. Choose **Export** and pick a destination folder.
3. Set format to JPEG and choose a quality or resize preset.
4. Click **Export** and confirm the file count in the summary dialog.

**Gotcha:** Exporting offers quality and size options but does not strip location metadata unless you enable that option in the export dialog.

## FAQ

### How does Mylio keep devices in sync without a cloud library?

Mylio syncs device to device over your account, and devices must be online at the same time to exchange changes. Optional cloud services can relay or store copies.
​
### Can I keep original files outside the Mylio folder?

Yes, linked folders let Mylio index photos in place rather than importing them. The originals remain wherever you stored them, and Mylio tracks their location.

### What happens when a synced device is offline for a long time?

Changes queue on each device and reconcile the next time it connects. Large backlogs can take a while, so leave devices online until sync completes.
​
### Does face tagging work on photos without names entered yet?

Mylio groups detected faces and suggests matches based on names you confirm. Accuracy improves as you confirm or correct suggestions.

## Notes

Mylio is a trademark of Mylio. Windows is a trademark of Microsoft. Screen labels and menu paths may differ slightly between Mylio releases, so check the in-app help for your installed version.

<!-- m:008b6bd07a -->

