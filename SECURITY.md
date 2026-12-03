# Security Policy

## Supported versions

Dawn is currently an early, pre-release Windows project. Only the latest
`master` branch and the most recent published preview build receive security
fixes. There is no long-term support release yet; supported versions will be
listed here when stable releases exist.

## Reporting a vulnerability

Please do **not** open a public issue for a security problem.

Use GitHub's private vulnerability reporting:

- <https://github.com/FluffyChi-Xing/fluffy-dawn/security/advisories/new>

Include, when possible:

- the affected version or commit;
- Windows version and whether the game is installed;
- a minimal reproduction or proof of concept;
- the impact (for example: arbitrary file write, path traversal, unsafe
  archive extraction, unchecked executable content, secret exposure);
- any logs or screenshots with personal paths and account data removed.

Do not attach proprietary game files, EA account data, tokens, or other
secrets. Synthetic `.scmod` files and synthetic save directories are preferred.

## Scope

In scope:

- the Dawn launcher code in `apps/` and `crates/`;
- `.scp` reading/writing, hashing, reconstruction, and reconciliation;
- native `.package` installation and removal, including target-folder checks,
  temporary files, backups, and path safety;
- UI/theme/locale handling where it can cause unsafe behavior;
- build and packaging scripts.

Out of scope:

- the SimCity (2013) game itself, EA App/Origin, or EA account and entitlement
  issues;
- vulnerabilities in third-party mods or their contents;
- OpenSCP developer-tool issues (report those to the OpenSCP repository);
- social engineering, denial of service against third-party services, or
  attacks requiring a compromised local administrator account.

## Safe harbor

Good-faith security research that follows this policy is welcome. We will not
pursue legal action for accidental, non-destructive issues discovered while
testing Dawn, provided you do not access other users' data, do not damage game
installations or saves, and give the maintainers a reasonable opportunity to
respond before public disclosure.

## Response

This is a community project without a guaranteed response SLA. The maintainer
will acknowledge a report as soon as practical, ask for clarification when
needed, and coordinate a fix and disclosure timeline with the reporter.
