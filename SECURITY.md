# Security Policy

Security, privacy, and strict respect for third-party Terms of Service are foundational to `gemini-dock`.

## Security & Privacy Architecture

1. **Official CLI Only (No Credential Scraping)**
   - `gemini-dock` never extracts unofficial OAuth tokens, never reverse-engineers private APIs, and never hooks into editors or browsers.
   - Authentication for Google Gemini happens exclusively inside Google's official [`@google/gemini-cli`](https://github.com/google-gemini/gemini-cli) (or `agy`), launched directly by the user.
2. **Pre-Send Secret Guard**
   - Before dispatching a prompt or headless `gemini-dock ask` query, outgoing prompt text and inline attachments (`@clipboard`, `@error_snap`) are scanned locally for common API key and secret token patterns so users can mask them in one click before anything leaves the machine.
3. **OS-Level Process Sandboxing & No Hidden Focus Stealing**
   - Subprocesses spawned by `gemini-dock` run with OS process-group/job cleanup (so child processes terminate cleanly on cancel or exit) and without flashing terminal windows.
4. **100% Local & Zero Telemetry**
   - `gemini-dock` contains zero analytics, crash-reporting beacons, or hidden network requests. Chat history, FTS5 search indexes, and settings remain strictly on your local machine.
5. **Verifiable Release Artifacts**
   - Official GitHub Releases include `SHA256SUMS.txt` generated directly in GitHub Actions, and both `scripts/install.ps1` and `scripts/install.sh` automatically verify checksums before installing.

## Supported Versions

| Version | Supported |
| :--- | :---: |
| Latest release (`0.2.x`) | :white_check_mark: |
| Older tags (`0.1.x`) | :x: |

## Reporting a Vulnerability

If you discover a security vulnerability (such as a Secret Guard bypass, command-injection risk, or unsafe path handling):

1. **Please do not open a public GitHub issue** with exploit details.
2. Report it privately using **GitHub Security Advisories** (`Security` → `Advisories` → `Report a vulnerability` on this repository).
3. Include:
   - Affected version and operating system
   - Clear reproduction steps or proof-of-concept
   - Potential impact and any suggested remediation

We aim to acknowledge reports within **72 hours** and coordinate a fix and disclosure timeline with you.
