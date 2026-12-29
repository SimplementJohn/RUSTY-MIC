# Security

## Report a vulnerability

Report it privately: [Security > Report a vulnerability](https://github.com/SimplementJohn/RUSTY-MIC/security/advisories/new).

Do not open a public issue or pull request for it before a fix is released.

| Include | Example |
|---|---|
| Version and system | `0.2.0 on Windows 11 25H2` |
| What an attacker can do | Listen to the microphone, run a command, change another device or file |
| Who can trigger it | Somebody who sends a crafted preset, or another program on the computer |
| Steps or proof | `file:line`, a crafted preset |

Leave out names, addresses, file paths and devices of yours.

## Supported versions

Only the latest release gets security fixes.

## What to expect

- The sound of the microphone stays in the memory of this computer. It is never recorded, written to a file or sent.
- The filtered sound goes to the virtual microphone. Every program that Windows lets use a microphone can hear it there, as with any other microphone.
- The only network access is GitHub, for updates. It can be turned off in the menu of the icon near the clock. GitHub sees the address of the computer that asks.
- A preset is data, also one from somebody else: it is read, never run, and its numbers are brought between the ends of each setting.
- Settings and presets are JSON files in the folder of the user, not encrypted. They name the devices you chose.
- Only the name of the virtual microphone takes the rights of an administrator. Windows asks each time, and the program refuses to rename any other device.
- VB-CABLE is a driver by VB-Audio. A problem in it goes to them.

## Updates

RUSTY-MIC installs a new version only when its Ed25519 signature is valid for that version, that architecture and those exact bytes. The key is its own, in a GitHub environment that only version tags can use, and the public key is in the source.

A build made from source updates itself only once it is installed. Before that, it reports new versions and installs none.

## Verify a download

Every release file is built by `.github/workflows/build.yml` from the tagged commit. The release job signs a build provenance attestation for each file and lists all files in `SHA256SUMS`. The two `.exe` files are the same program. They have no Authenticode signature, so Windows SmartScreen may warn.

Check that a file came from this repository's workflow, unchanged:

```sh
gh attestation verify rusty-mic-<version>-windows-x64.exe --repo SimplementJohn/RUSTY-MIC
```

Or compare its checksum with the line in `SHA256SUMS`:

```powershell
Get-FileHash rusty-mic-<version>-windows-x64.exe
```
