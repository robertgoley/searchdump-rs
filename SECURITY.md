# Security policy

## Supported versions

Security fixes are released for the latest minor release line only.

| Version | Supported |
|---|---|
| 1.5.x (latest) | yes |
| older than 1.5 | no, please upgrade |

Fixes ship as a patch release on GitHub (Linux archives, `ghcr.io/robertgoley/searchdump-rs` images)
and on [crates.io](https://crates.io/crates/searchdump-rs).

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

Report it privately through GitHub:
[Security → Report a vulnerability](https://github.com/robertgoley/searchdump-rs/security/advisories/new).

Include what you can of:

- the searchdump-rs version (`searchdump --version`), how you installed it, and the image tag if any;
- the Elasticsearch / OpenSearch version and the command line (with credentials removed);
- what happens and what you expected, plus a minimal reproduction if possible.

You should get an acknowledgement within a week. Confirmed issues are fixed in a patch release and
published as a GitHub security advisory, crediting the reporter unless you ask otherwise.

## Scope

- **In scope:** the `searchdump` and `searchdump-multi` binaries, the published crate, and the
  published container images: for example credential leaks in logs or errors, TLS verification
  bypasses, unsafe handling of untrusted dump files or cluster responses, path traversal.
- **Known and tracked:** dependency advisories and base-image CVEs are scanned on every push and weekly.
  Their status, including accepted base-image CVEs that have no upstream fix yet, is in
  [`SECURITY-CVE.md`](SECURITY-CVE.md). A scanner finding already listed there does not need a report.
- **Out of scope:** vulnerabilities in Elasticsearch or OpenSearch themselves; please report those upstream.

searchdump-rs is provided "as is", without warranty; see [LICENSE](LICENSE) and the
[Disclaimer](README.md#disclaimer).
