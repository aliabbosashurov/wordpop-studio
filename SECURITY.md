# Security policy

## Supported versions

Security fixes are made for the latest release only.

| Version | Supported |
| --- | --- |
| 0.1.x | Yes |

## Reporting a vulnerability

Please do not open a public issue for a security problem.

Use GitHub's private reporting instead:
[Report a vulnerability](https://github.com/aliabbosashurov/wordpop-studio/security/advisories/new).

Include what you found, how to reproduce it and the version you tested. You can expect an acknowledgement
within a week. Once the problem is confirmed, a fix is prepared and released, and you are credited in the
release notes unless you prefer otherwise.

## What is in scope

WordPop Studio runs locally and makes no network requests of its own. The areas worth looking at are:

- opening untrusted template, project or CSV files;
- the JSON pasted into **From JSON**, including file paths it refers to;
- the commands the app runs: `ffmpeg`, `ffprobe`, the Swift helper used for background removal, and the
  optional user-configured removal command;
- the asset protocol scope the web view is allowed to read.
