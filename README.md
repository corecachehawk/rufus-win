<h1 align="center">Rufus - Bootable USB Creation Utility on Windows 10/11</h1>

<p align="center"><i>A Windows utility that writes ISO images to USB flash drives and formats removable media. It supports BIOS and UEFI targets, FAT32 and NTFS file systems, and optional bad-block checks after writing.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ea580c?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Rufus on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://corecachehawk.github.io/rufus-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Rufus is a standalone Windows executable that writes an ISO image or disk image onto a USB flash drive so the drive can boot a PC. The Windows build handles device enumeration, partition scheme selection (MBR or GPT), file system choice (FAT32, NTFS, exFAT, UDF), and the raw sector write to the target device. It also formats drives and runs a read-back check to verify the written data.

The build runs directly against the Windows storage stack through the device I/O control interface and requires administrator rights to open a physical drive handle. The user chooses the target device, partition scheme, file system, cluster size, and ISO source; Rufus pre-selects partition scheme and file system based on the detected ISO and the firmware type of the host, and the user can override every one of those defaults before starting the write.

## Capabilities

* Enumerates physical USB devices through the Windows device I/O control interface and lists them by drive letter, label, capacity, and bus type.
* Writes ISO and disk images to a USB device sector by sector, with an optional bad-block check pass after the write completes.
* Formats removable media as FAT32, NTFS, exFAT, or UDF, with selectable cluster size and quick or full format.
* Creates a Windows To Go workspace on a USB drive from a Windows ISO, including the boot files and partition layout.
* Downloads a Windows ISO or a UEFI Shell image through an integrated HTTP fetch dialog when no local image is present.
* Computes MD5, SHA-1, SHA-256, and SHA-512 checksums of the selected image and compares them against a pasted or loaded checksum file.
* Writes a persistent partition for Linux ISOs that support persistence, with a user-set size in megabytes.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (1809) | Windows 11 (23H2 or later) |
| CPU | 1 GHz x86 or x64 | 2 GHz x64, dual core |
| RAM | 512 MB | 2 GB |
| Network | Not required for local ISO writes | Required for the ISO download dialog |
| Storage | 8 GB USB flash drive | 16 GB or larger USB 3.0 drive |
| Firmware target | BIOS or UEFI | UEFI with GPT partition scheme |

## Format Comparison

| Format | Max file size | Boot support | Write speed on USB 3.0 | Best for |
|---|---|---|---|---|
| FAT32 | 4 GB per file | BIOS and UEFI | About 30 MB/s | Small ISOs, UEFI-only targets, broad firmware compatibility |
| NTFS | 16 TB per file | UEFI (BIOS needs a chainloader) | About 35 MB/s | Windows ISOs with install.wim over 4 GB |
| exFAT | 16 EB per file | UEFI on most boards | About 34 MB/s | Large images and cross-platform data drives |
| UDF | 2 TB per file | UEFI on newer boards | About 32 MB/s | ISOs that ship a UDF layout, optical-style media |
| Windows To Go | 16 TB per file | UEFI and BIOS | About 28 MB/s | Running a full Windows install from the USB drive |

Pick FAT32 when the ISO fits under 4 GB and the target PC boots UEFI. Pick NTFS when a Windows ISO contains an install.wim larger than 4 GB and the target firmware reads NTFS. Pick Windows To Go only when the goal is a portable Windows installation rather than an installer.

## Configuration Reference

Rufus keeps its settings in the user profile and writes logs next to the executable unless redirected.

| Path | Purpose |
|---|---|
| `%APPDATA%\Rufus\` | Stores `rufus.ini` with the last used device, partition scheme, file system, and check options. |
| `%LOCALAPPDATA%\Rufus\` | Holds per-user temporary files extracted from the ISO during a write. |
| `%PROGRAMDATA%\Rufus\` | Holds machine-wide settings when Rufus is run from a shared install location. |
| `%USERPROFILE%\Downloads\` | Default location the ISO download dialog saves fetched images to. |
| `%TEMP%\Rufus\` | Staging directory for the extracted boot files and the log buffer. |

## Everyday Usage

* Plug in the USB drive, launch `rufus.exe`, and confirm the drive appears under Device with the correct capacity and letter.
* Click SELECT and pick the ISO, then leave Partition scheme on GPT and File system on FAT32 unless the ISO exceeds the 4 GB limit.
* Set the bad-block check count to 1 pass for a quick verification or 2 passes for a full read-back of the written sectors.
* Press START, accept the warning that the target device will be erased, and wait for the progress bar and the status line to report Ready.

## FAQ

### Does Rufus work on a USB drive that already contains data?

Yes, but the write erases the existing partition table and file system on the selected device. Back up the drive contents before pressing START.

### Can Rufus write an ISO larger than 4 GB to a FAT32 drive?

No. FAT32 caps a single file at 4 GB, so a Windows ISO with a large install.wim fails on FAT32. Choose NTFS or split the image first.

### What does the bad-block check actually measure?

It reads back every sector Rufus wrote and compares it to the source image. It reports unreadable or mismatched sectors, which indicates a failing flash cell or a bad cable.

### Can Rufus create a drive that boots on both BIOS and UEFI systems?

Yes, when the ISO supports both. Select MBR for the partition scheme with FAT32, which most BIOS and UEFI firmware read, and confirm the ISO includes both boot loaders.

## Notes

Rufus is developed by Pete Batard and distributed under the GNU GPL v3. Windows, BIOS, and UEFI are trademarks of their respective owners. This page is an independent reference and is not affiliated with the Rufus project.