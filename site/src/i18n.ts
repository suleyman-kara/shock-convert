export const REPO = "https://github.com/suleyman-kara/shock-convert";

export const WINGET_ID = "SuleymanKara.ShockConvert";
export const WINGET_CMD = `winget install ${WINGET_ID}`;

export const T = {
  features: [
    { t: "Custom conversion", d: "Choose a size, quality and background colour. Save your settings as a menu shortcut." },
    { t: "Batch processing", d: "Select several images and convert them together. Existing files keep their names and contents." },
    { t: "Local processing", d: "Built-in conversions run on your PC. Keep photo metadata, remove GPS coordinates or strip EXIF entirely." },
    { t: "PDF merging", d: "Reorder PDFs, keep bookmarks and form fields, and attach signed originals." },
  ],
  download: {
    title: "Install",
    version: "Version",
    winget: "WinGet",
    wingetHint: "Paste into Windows Terminal or PowerShell. New releases may take a few days to appear in WinGet. Use the installer below for the latest version.",
    setup: "Installer (.exe)",
    setupHint: "If you can't use winget. No admin rights needed; uninstalls cleanly from Apps.",
    portable: "Standalone exe",
    portableHint: "No installation; can also be installed with shock-convert install.",
    all: "All releases and release notes",
    checksum: "SHA-256 checksum",
    reqTitle: "Requirements",
    req: ["Windows 10 or 11 (64-bit)", "App Installer for the WinGet option"],
    smartTitle: "\"Windows protected your PC\" warning",
    smart: "Windows may flag an unsigned installer. Check the download source and compare its SHA-256 checksum with the release before running it.",
  },
  faq: {
    title: "Frequently asked questions",
    items: [
      { q: "Where is the menu on Windows 11?", a: "Select an image in File Explorer, right-click and open Show more options. Choose Shock Convert and a format." },
      { q: "Is it paid?", a: "No. Shock Convert is free and open source." },
      { q: "Does uninstalling leave anything behind?", a: "No. Uninstalling removes the menu, registry entries, program folder and log file. Your presets.toml is kept." },
      { q: "Can I combine PDFs?", a: "Yes, starting with version 1.0. Select at least two PDFs, right-click and choose Shock Convert ▸ Combine PDFs. The result is unsigned. You can attach signed originals for separate verification." },
      { q: "I found a problem — where do I report it?", a: "On the Issues page on GitHub. Attaching %LOCALAPPDATA%\\ShockConvert\\log.txt helps a lot." },
    ],
  },
  footer: { license: "Apache-2.0 license", issues: "Report an issue", releases: "Releases" },
};
