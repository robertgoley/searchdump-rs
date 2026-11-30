# Handoff: searchdump-rs 1.5 (branch `release/1.5`)

Self-contained pickup document. Owner: Robert Goley. Repo: https://github.com/robertgoley/searchdump-rs.
Times are America/New_York.

## 1. Where things are

- `release/1.5` was cut from `main` at c485d2b (1.4.0 + L4-033). Worktree on grokbox: `/workspace/rel-1.5`;
  notes and scratch in `/workspace/rel-1.5-notes/`.
- Headline: **multi reliability and operability**. Items N15 (docs drift), N01 (multi SIGTERM/SIGHUP), N06
  (`--retryChildren`), N13 (hardening, password file/stdin), N09 (fuzz + proptests), N14 (full `cargo update`,
  t282u) as L5-001..L5-009; follow-ups L5-010..L5-014 (public allowlist, publishers, vet prune, docs, ETXTBSY);
  L5-015 base pin refresh (security base_refresh run 46486465518); 8be7492 version 1.5.0.
- **Released as 1.5.0 (Robert t284u, 2026-11-30):** the first release-build on 8be7492 (run 46493664451) failed
  the RC behaviour diff (SUP-016): N13's `PR_SET_DUMPABLE=0` stops an unprivileged strace from reading syscall
  arguments (raw pointers instead of paths, 331 unsigned entries); all 17 cases and egress were fine. Nothing was
  published or pushed by it. Fix L5-016 (9339ca4, `scripts/sup/trace.sh`: strace as root via `sudo -n`, binary as
  the invoking user via `strace -u`; the binaries keep the hardening). Robert approved (t284s1264) moving the tag:
  annotated `v1.5.0` (message `searchdump-rs 1.5.0`) moved from tag object 1cb7e6b (8be7492) to tag object
  518da98 on 9339ca4, force-pushed only that tag. Release-build run 46500165722 succeeded (behaviour diff
  `RC_DIFF` OK, 5 image jobs, draft). Published and Latest: https://github.com/robertgoley/searchdump-rs/releases/tag/v1.5.0
  (id 463906804). `main` = `release/1.5` = 9339ca4 plus this docs commit. No PR.
- CI on 9339ca4 (main): ci 46500131541 success, security 46500131583 success.

## 2. Rules (standing)

- Run `scripts/sup/secret-scan.sh` before every push (check its exit status, not a piped tail).
- Named-file `git add` only; no force push (the one approved v1.5.0 tag move aside), never delete branches,
  tags or files without approval; no PRs; isolated podman stores only (`/workspace/perf-1.4/env.sh`).

## 3. Release 1.5.0 verification (2026-11-30)

- **Assets** (11): 4 tarballs (x86_64/aarch64 gnu/musl) + `.sha256`, CycloneDX SBOM + `.sha256`, `SHA256SUMS`.
  `sha256sum -c SHA256SUMS` OK for all 5, each `.sha256` OK; `gh attestation verify` OK for all 5 files.
  x86_64 gnu and musl: `searchdump 1.5.0` / `searchdump-multi 1.5.0`. aarch64: ELF aarch64 (not executed, no qemu).
- **Images** (`ghcr.io/robertgoley/searchdump-rs`), pulled digests == release-build log; each prints
  `searchdump 1.5.0` / `searchdump-multi 1.5.0`, user 65532:65532; `gh attestation verify oci://...@digest` OK:
  - `latest`, `1.5.0`, `1.5.0-dhi-debian`: `sha256:0592a29244e1155464298add67cd416b242235c57afb1849207e161d00764040`
  - `1.5.0-dhi-alpine`: `sha256:5639f41aa1c2bbc3183be216997b265672bf7588de84eaf3c4b9aae9fd7fcb1e`
  - `1.5.0-dhi-static`: `sha256:ba4a2d741831a9489600d49013d29be61bcfe5ac20dc8fbad68e58bcabb47171`
  - `1.5.0-public`: `sha256:8ff17e79ec82c608c526cd29c17dbd204c09c8ded9990cb43545442aa22e864c`
  - `1.5.0-alpine`: `sha256:d13da4aad0b0054f6c5a8e5535a0438ff74c03f9c329bab7fb25b320741309b3`
- **Scan (grype 0.121.0 / trivy 0.76.1, Makefile ignore rules):** dhi-debian, dhi-alpine, dhi-static and alpine
  pass both (0 High/Critical after the rules). `public` fails as documented: grype 24 ids, trivy 19 ids, every one
  already in SECURITY-CVE.md / the dhi-debian accepted lists; no new rules added.
- **Smoke (it-os-sec-l4tls, 127.0.0.1:19252, private CA, OpenSearch 2):** released x86_64 gnu binary dump+load
  200/200 (mapping + data); `searchdump-multi` dump (200 docs, gz) and load after deleting the source: 200.
  Image `:1.5.0` dump identical to the binary dump (sorted), image load 200/200, image `searchdump-multi` dump 200.
  Indices removed, container stopped. Note: the node was recreated today with `scripts/it/up.sh
  opensearch-secure` (RUN_ID=l4tls, PORT=19252, env `/tmp/l4-it-15/env`) after the local L5-016 trace check's
  `down.sh` (no RUN_ID) removed the old stopped container from the edrs-1.4 store.
- **Behaviour profile:** the baseline stays `results/profiles/v0.1.0.json` (as in 1.4); `--write-baseline` for
  v1.5.0 was not run.
