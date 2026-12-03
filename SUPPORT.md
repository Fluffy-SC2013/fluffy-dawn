# Support

## Before asking

1. Read [README.md](README.md) and the [design documents](docs/design/).
2. Search existing [issues](https://github.com/FluffyChi-Xing/fluffy-dawn/issues).
3. Check the current scope: Dawn is a Windows launcher preview. Game launching,
   SCMOD installation, dependency/conflict solving, playset switching, and save
   editing are not available yet.

## Where to ask

| Need | Where |
|---|---|
| Bug in Dawn | [Bug report](https://github.com/FluffyChi-Xing/fluffy-dawn/issues/new?template=bug_report.yml) |
| Feature request | [Feature request](https://github.com/FluffyChi-Xing/fluffy-dawn/issues/new?template=feature_request.yml) |
| Documentation problem | [Documentation issue](https://github.com/FluffyChi-Xing/fluffy-dawn/issues/new?template=documentation.yml) |
| Usage question | [Question](https://github.com/FluffyChi-Xing/fluffy-dawn/issues/new?template=question.yml) |
| Security vulnerability | Follow [SECURITY.md](SECURITY.md); do not open a public issue |
| Mod development / `.scmod` authoring | [OpenSCP](https://github.com/FluffyChi-Xing/fluffy-open-scp) |

If GitHub Discussions is enabled for the repository later, general discussion
can move there; issues remain the tracked work queue.

## What Dawn does not support

- EA App/Origin account, entitlement, or installation repair issues;
- SimCity (2013) gameplay, save corruption caused by the game or other tools,
  or online services;
- the contents or behavior of third-party mods;
- OpenSCP project/build questions — use the OpenSCP repository.

## Reporting a good bug

Include:

- Dawn version or commit, Windows version, and whether the game is installed;
- exact steps to reproduce and what you expected;
- screenshots or a screen recording for UI issues;
- the relevant part of `%LOCALAPPDATA%\FluffyDawn\logs\` if it exists;
- `.scp` status from Dawn's Diagnostics page, with personal paths redacted.

Never include EA tokens, account credentials, or proprietary game files.
