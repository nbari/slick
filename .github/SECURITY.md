# Security Policy

## Supported Versions

Security updates are provided for the latest published `slick` release. Users
should upgrade to the newest release before reporting a problem.

| Version         | Supported |
| --------------- | --------- |
| Latest release  | ✅        |
| Older releases  | ❌        |

## Reporting a Vulnerability

Please do not open a public GitHub issue or discussion for a suspected
security vulnerability.

Report vulnerabilities privately, either through
[GitHub private vulnerability reporting](https://github.com/nbari/slick/security/advisories/new)
or by emailing [nbari@tequila.io](mailto:nbari@tequila.io). Include, when
possible:

- A description of the vulnerability and its potential impact
- The affected `slick` version (`slick --version`), platform, shell and
  terminal
- Steps to reproduce the issue or a minimal proof of concept
- Whether the issue involves prompt rendering and escaping (branch names,
  paths, environment values, kubeconfig contents), the background `git fetch`,
  the cache files under `~/.cache/slick`, the Zsh integration scripts, or the
  release artifacts
- Any suggested mitigation or fix

You can expect an initial response within 48 hours and a status update within
seven days. If the report is accepted, the maintainer will coordinate a fix
and release timeline based on its severity and complexity. If it is declined,
the response will explain why it is not considered a vulnerability.

Please keep the report confidential until a fixed release is available or a
disclosure timeline has been agreed upon.

## Scope

Reports about vulnerabilities in `slick` itself or in the way it uses its
dependencies are in scope. A typical example is text that slick reads (a git
branch name, a directory name, an environment variable, a kubeconfig context)
being executed or interpreted by the shell instead of printed.

General support questions and vulnerabilities that only affect an upstream
dependency should be reported to the relevant upstream project unless `slick`
uses the dependency in an exploitable way.
