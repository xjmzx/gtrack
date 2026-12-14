# gtrack — backlog

## Remote state: CI status, or release artifacts

Two candidate columns, noted 2026-08-27. **Either would be gtrack's first
network call beyond git**, which is the decision to make before the feature.

### The prompt

A CI failure in `macos-node/radio-scan` sat unread in the GitHub notifications
inbox for a week and was then misattributed to a different repository. A red X
in that inbox looks the same whether it is live or long since fixed — the run
that failed on 19 Aug had been green again since 25 Aug. gtrack already knows
every repository on the machine; it does not know which of them is red *now*.

### Option 1 — CI status column

Latest workflow-run conclusion per repository.

- Source: `gh run list --repo <slug> --limit 1`, shelling out exactly as the
  git calls do. That keeps gtrack free of token handling: `gh` owns the
  credential, gtrack never sees one, and the no-secrets property holds.
- Covers **all** CI, not just releases — the failure that prompted this was a
  per-push CI run, and `radio-scan` is the only repo here running CI on every
  push rather than only on tags, so it is the only one with real exposure.
- Cost: one call per repository. Unauthenticated public reads are 60/hour,
  which 58 repos would exhaust in a single sweep; via `gh` it is 5000/hour.

### Option 2 — release artifacts

What is actually published against the latest tag.

- Source: `gh release view <tag> --json assets`.
- Answers a question gtrack raises but cannot close: it shows the latest tag
  and how far `HEAD` has drifted past it, but not whether that tag produced
  anything. Two live examples — `gtrack v0.1.2` was tagged before this repo had
  a release workflow, so it has no artifacts at all; `nchat v0.1.0-beta.1` was
  never tagged, so its release exists only as a local build.
- Also catches a tag whose release run failed: the release exists, the assets
  do not.

### The shared question, and it is the real one

gtrack is local-only today — git and the filesystem, nothing else. That is why
it opens instantly, works offline, and has no auth story to get wrong. Adding
either column means:

1. **Explicit, never implicit.** A network call per repository belongs behind a
   button like Fetch, not on open. Fifty-eight calls on launch would make a
   glanceable tool something you wait for.
2. **Staleness stated, as everywhere else.** A CI column silently showing
   week-old data is the same class of fault as ahead/behind computed against
   un-fetched refs — a confident wrong answer, which this tool exists not to
   give. Whatever lands must carry its own freshness the way `fetched` does.
3. **No tokens in gtrack.** Shelling out to `gh` keeps the credential outside
   the process. A token in `gtrack.json` would make this the first component of
   the suite holding a secret it does not need.

**Leaning toward option 1.** It fixes the failure actually observed; option 2
closes a rarer gap that is already visible indirectly, and a missing artifact is
usually the *consequence* of a failed run that option 1 would have shown first.

## Git and grasp: show where a push lands

Direction recorded 2026-12-13, not built. gtrack becomes the tracker for both
kinds of hosting the suite uses: **g**it on GitHub and **g**rasp, git over
Nostr. The name stays. nref's half, and which app holds which fact, is in
`nref/docs/schematics-plan.md`.

### Already there

`nostr://` remotes are recognised and fetched, a root can be given its own
label (`ngit`), and since v0.1.19 `ngit/ndisc` can be `no push` without
touching the GitHub checkout of the same name.

### Wanted

- ~~**An `ngit` project under `mine`**, from `~/code_ngit`, alike on macOS and
  Linux.~~ Built 2026-12-14: it is a default root and a mirror folder, so
  everything in it lists under `ngit` and is `no push`. Linux needs
  0.1.20 and no config.
- ~~**The npub address on the row**~~ Built 2026-12-14 (0.1.21), on the group
  heading, with a row showing its own only where it differs. No tab of its own:
  seven of eight repos share one address, and grasp repos are still `mine`.
  As first written, so it is visible where a local push lands:
  the npub (shortened, full on hover, click to copy), the grasp server and the
  repo name. All of it is in the remote, so this needs no network call. Two
  forms exist: `nostr://<npub>/<relay>/<repo>` and
  `nostr://<nip05>/<repo>`; the second names no npub and should be shown as
  written rather than resolved.

### Proposed, not agreed

- ~~**Is the mirror in step with its GitHub twin?**~~ Built 2026-12-14 (0.1.21)
  as `N due`, and narrower than written here: a mirror is meant to lag between
  minor releases, so only a missing minor release is said. Betas are left out;
  which of them belong on grasp is a decision no tag records.
- **A grasp tab**, only if grasp is used for more than mirroring: issues and
  patches from other people, or which relays and servers hold a repo. That means
  talking to relays, which gtrack does not do today.
- **An export of what gtrack knows** (hosting, version, latest tag) for nref to
  read, if nref does not read the checkouts' remotes itself.
