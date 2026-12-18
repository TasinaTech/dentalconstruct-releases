# DentalConstruct downloads

Installers for DentalConstruct, the CBCT viewer and planning program from
Tasina Technologies, LLC.

**Download the newest version:** [Releases](https://github.com/TasinaTech/dentalconstruct-releases/releases/latest).
Take `DentalConstruct-Setup-<version>.exe` (the installer). The
`-windows-x64.zip` is a portable copy that runs without installing.

DentalConstruct needs a licence key. Support: support@tasina.tech,
https://tasina.tech.

## What else is here

This repository holds release files only, never source code. Installed
copies of DentalConstruct look for new versions in the signed update
manifests on this repository's GitHub Pages site
(`channels/beta.json`, `channels/stable.json`). A manifest is used only
when its signature verifies under a key built into the program, and an
installer only when its size, SHA-256 and code-signing publisher match.

- `tools/update-manifest.ps1` writes and signs the manifests, and
  `tools/update_keys.rs` lists the public keys the program trusts. Both are
  copies of the files of the same names in the DentalConstruct source.
- `.github/workflows/publish-update.yml` signs the manifest for a release
  (run by hand), and `refresh-update-manifests.yml` signs the manifests
  again each week so they do not expire.
