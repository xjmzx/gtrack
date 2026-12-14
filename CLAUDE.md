# gtrack — notes for Claude

Read-only tracker for the git checkouts on this machine: versions, releases and
repo health. Tauri 2 · React. A development tool, not a music one.

## SUITE.md is a starting reference, not a rulebook

[`../ndisc/SUITE.md`](https://github.com/xjmzx/ndisc/blob/main/SUITE.md) is
where gtrack's palette, top-bar grammar and dev/release split came from, but
gtrack is not an n-suite app. The naming says which is which: `n*` apps
(ndisc, nview, nplay…) follow the suite's design rules strictly; an app that
starts from an n-suite design and takes another letter — `g` here — may derive
its own. So a SUITE.md design rule is a default for gtrack, and departing from
it on purpose is allowed. Departures so far:

- **The chrome is achromatic (2026-09-19).** Colour is reserved for syntax —
  repo states, `private`, the banners — and everything else is neutral grey:
  ground, surfaces, text, wordmark, the primary button. This is what marks
  gtrack as a co-developed *tool* rather than a project. A new colour in the
  chrome is a regression; the palette note in `src/index.css` has the detail.
- **The margin bar's 45° group ends** break the square-corner rule.

The platform notes are another matter. Still read it **before making a
platform-sensitive choice**: it records constraints invisible on the machine
you are working on, and those are facts about the platforms, not design.

## Build and verify

```
make dev      # hot reload
make check    # npm run build (tsc + vite) + cargo check
make test     # unit tests — cargo, then vitest
make build    # release
```

The scanner also runs headless, which is how to check it without a window:

```
cd src-tauri && cargo run --example scan            # local refs only
cd src-tauri && cargo run --example scan -- --fetch # fetch first
```

## The one rule

**gtrack never writes to a repository.** No command may. The only side effect
in the entire app is `git fetch` updating remote-tracking refs, and only when
explicitly requested. This is what makes it safe to point at fifty working
trees, and it is not negotiable — a tool that might modify a repo is a tool you
hesitate to run, which defeats the point of it.

The one file the window does write is gtrack's own config, and only its
`archived` list (the per-row archive toggle, `set_archived`). That is not a
repository, and the write is kept narrow on purpose: it edits the JSON in place
rather than serialising `Config`, so absent fields keep falling back to their
defaults, unknown keys survive and the key order holds; a malformed file is
refused rather than repaired; and the row splices the one changed flag instead
of rescanning, since a rescan without a fetch would drop what the last fetch
found and fetching to answer a toggle would be an implicit fetch.

## Traps specific to this repo

- **Never fetch implicitly.** Ahead/behind computed against un-fetched refs
  report already-pushed commits as unpushed. That is a *confident wrong answer*
  and it has cost two people a real investigation. Every row carries `fetched`;
  the UI must always say which it is. Adding a convenient auto-fetch on open
  would undo the tool's main correctness property.
- **Fetch the tracked remote, never `--all`.** One broken auxiliary remote
  fails the whole fetch and marks healthy repos unreachable — a mistake made
  for real before this app existed.
- **Only zero-byte `.git/*.lock` files are reported.** A lock with content may
  belong to a live operation; advising deletion there could break a running
  git. The check also skips `.git/objects` and `.git/modules`, which are large
  and hold nothing worth finding.
- **Cargo versions are read with a line scan that stops at the next table.** A
  `version = ` under `[dependencies]` must never be mistaken for the crate's
  own; there is a test for exactly that.
- **Versions "agree" when files are absent.** Only two files that both declare
  a version can disagree — most repos here have just one, and flagging those
  would make the signal useless.
- **Anything keyed by a TypeScript union must be a `Record`, not an array.**
  `SEVERITY_RANK` was `readonly Severity[]`, which is under no obligation to
  list every member of the union it names. A `hold` tone was added to
  `Severity` and not to the rank; `indexOf` answered -1, `Math.min` took it,
  `SEVERITY_RANK[-1]` was `undefined`, and the group dot dereferenced it and
  took React down — a blank window, past a green typecheck, `make check`, a
  release build and two installs. `Record<Severity, _>` makes the same omission
  a compile error. The rule generalises: `DOT` and `Counts` were already keyed
  this way and neither could have failed like that.
- **The frontend has tests now, and `make check` is not one of them.** `check`
  is `tsc && vite build` plus `cargo check` — it proves the code compiles, and
  says nothing about `bucket` / `severity` / `groupSeverity`, which is where
  the flags Rust computed become a colour, a count and a filter. That trio
  shipped a crash while 26 Rust tests stayed green. `src/lib/tauri.test.ts`
  walks every member of `Severity` and `Bucket` rather than picking cases,
  because the bug was never a wrong answer — it was a missing key.
- **Shelling out to `git` is deliberate**, not laziness. Fetching uses the
  machine's own SSH config including per-account host aliases; libgit2 would
  need separate credential plumbing and would get it subtly wrong.
- **Flag the property, not the protocol.** `unpinned` covers `https://` *and*
  bare `git@github.com:` because both resolve the account at push time — one
  through the credential helper, one through ssh-agent's key order. It was
  `https remote` for a while and missed the second half entirely, on a machine
  where every site repo was the second half. If a new remote form appears, ask
  whether it names the identity, not what scheme it uses.
- **SSH alias names are per-machine.** `github-xjmzx` on one box is `xjmzx` on
  another, so remote classification checks the *shape* of a URL, never a
  specific alias name.
- **A failed fetch is promoted to `orphan` only on a positive match.**
  `unreachable` is the default and stays the default. Never match the generic
  `could not read from remote repository` line git appends — it follows a
  refused key exactly as it follows a missing repo, and matching it would turn
  every unloaded ssh-agent into a deleted remote. The conservative direction is
  load-bearing: an orphan left as `unreachable` is only the status quo, where a
  blip mislabelled `orphan` is the confident wrong answer this tool exists not
  to give.
- **`orphan` needs a pinned remote as well as a positive match.** GitHub says
  *repository not found* to any account that cannot see a private repo, and an
  unpinned remote authenticates as whoever comes first. psync — private, on a
  bare `git@github.com:` — read as deleted for exactly that reason.
- **The visibility probe must not find a credential.** It runs with global,
  system and repository config all out of reach and prompts disabled. One
  helper or `insteadOf` rule getting through makes every private repo read as
  public, silently. It runs only after a successful fetch, which is the only
  thing that makes a refused anonymous read mean *private* rather than *gone*;
  and `private` is a field, never a flag, because any flag `bucket` does not
  know reads as dirty.
- **The account check names a key only when ssh would.** `IdentitiesOnly yes`
  and exactly one `IdentityFile`, or no claim — without the first the agent
  offers its own keys ahead of the file. An owner publishing *no* keys (every
  organisation) is unknown, never a mismatch.
- **Unpushed tags are asked only after a successful fetch.** A failed fetch
  makes `ls-remote` answer nothing, which compared naively reads as every tag
  unpushed.
- **`scan_repo` inspects only trees the roots would find.** The path arrives
  from the webview; matching it against `discover` is what keeps a string from
  pointing gtrack at any directory on the machine.
- **A remembered value has three answers, not two.** In `lib/memory.ts` a
  measurement of *nothing* (`null` — a key on the wrong account) must erase
  the memory, and *no measurement* (`undefined`) must keep it. Collapsing them
  either forgets every pass on a launch without a fetch, or keeps a green key
  beside `other account`. And a single-row update goes through `rememberOne`:
  the full `remember` prunes anything absent from its list, which for a list
  of one is everything else.
- **A single-repo fetch never turns the banner green.** It makes one row
  fresher, not the list current.
- **Tombstones match on directory name and nothing else.** A `retired` entry
  whose name is also found in the roots raises the on-disk contradiction. That
  is right when it is the same tree re-cloned, and a false alarm when it is a
  *different* repo that merely shares the name — several accounts scanned here
  hold same-named repos, separated only by their owner directory. Never
  tombstone a name that is not unique across the roots.
- **A root that does not exist is skipped silently, and it cuts both ways.**
  It is what lets one set of roots be true on every machine — whether that is
  the built-in defaults or a config copied between boxes. It is equally why a
  wrong root is invisible: nothing scanned looks exactly like nothing to find,
  and an empty result is the one failure a scanner cannot report. The answer is
  to keep the defaults correct everywhere, not to start warning on missing
  roots — a warning would fire on every machine that legitimately lacks one.
- **Nothing removes a tombstone, deliberately.** The list is append-only: the
  value of an entry is entirely in its age, since the confusion it prevents
  arrives late. The only signal that one should go is the on-disk
  contradiction, and gtrack shows it rather than resolving it — only the person
  who wrote the note knows whether the tree was re-cloned or the note was
  written early. Removal is a hand-edit, consistent with roots and groups,
  which have no editing UI either. `archived` is the exception: the row toggle
  writes it (see the one rule). `save_config` exists on the Rust side but is
  called from nowhere — the toggle deliberately does not use it.
- **Do not add a "delete this repo" action.** It is the most natural feature
  request the `orphan` flag will produce and the clearest possible violation of
  the one rule above. Emitting a path to act on elsewhere is fine; executing
  the removal is not.

## Retirement has three states and they are not interchangeable

Two of them are measured, one is declared, and conflating them is the mistake
this part of the code has already had to undo once.

- **`archive`** — no remote at all, or the name is listed in `archived`. Kept
  on purpose; the contents live nowhere else. A settled state: grey, never red,
  and not counted as a finding by the headless scanner.
- **`orphan`** — a remote exists and answers *no such repository*. Unsettled on
  purpose, and red until a decision is made. It has exactly two exits: drop the
  remote, and it becomes a derived `archive`; or delete the tree and leave a
  tombstone. What is missing is a decision, not a fix, which is why waiting
  does not clear it.
- **`retired`** — a tombstone in `gtrack.json`: a name, an optional ISO date,
  and a note saying what the repo was and where anything worth keeping
  survives. This is the only thing gtrack describes that it cannot scan; every
  other row measures something on disk. The date is optional so a backlog of
  already-deleted repos can still be written down — a tombstone from memory
  beats none.

`archived` and `retired` are *decisions* and hold on every machine; `roots` and
`groups` describe where things sit. Because the defaults now put one root per
GitHub identity under `~/code_gh` at the same relative path everywhere, a
machine following the convention needs no config file at all, and one that
diverges only needs to state the part that differs — every field falls back to
its own default independently. What remains is that a decision still has to be
replicated per box, which is the residual cost of keeping both kinds in one
file.

**Entries in `archived` and `no_push` may be root-qualified (0.1.19).** A
bare `ndisc` names every repo of that name; `ngit/ndisc` names only the one
under the root whose heading is `ngit` (`config::entry_names`). It exists for a
GitHub checkout and its nostr mirror sharing a name, where `no push` must land
on the mirror alone. The toggle still writes bare names; un-archiving removes
the bare name and this root's qualified entry, never another root's. A
qualifier is the root's *heading* — its `label`, else its folder name — so a
renamed label silently orphans the qualified entries that used it.

**In a mirror root the folder decides (0.1.20).** `Root.mirror` makes every
repo under it file under the root's heading and read `no push`, ahead of both
the groups and the `no_push` list (`Config::heading_for`, `is_no_push`).
`~/code_ngit` is the default one, so macOS and Linux sort it alike with no
config. A config that lists `roots` loses that default unless it repeats it with
`"mirror": true`.

**Archived repos leave their groups (0.1.22).** `lib/archived.ts` splits on the
`archive` *flag*, not on `bucket`, which calls an archive with a stale lock a
fault: it must go red in the archived section, not return to the live list. The
section's heading is keyed by its count on purpose. WebKitGTK moves a sticky
layer without repainting it, and left the old number on screen.

**`due` compares two rows (0.1.21).** `mirror.rs` fills it in after every row is
inspected, never inside `inspect`, or a fetching scan would compare a fresh
mirror with a twin another lane had not fetched yet. The twin is the same-named
checkout that *contains the mirror's commit*: `nping` exists under two accounts
and the name alone picks the wrong one. It is a field and not a flag, so
`bucket` keeps reading the row as held. The rule it follows is in SUITE.md.

## The upstream tab is a different question, not a second copy

`upstream` in `gtrack.json` (default root `~/code`, `inactive_days` 365) lists
other people's projects, cloned to follow and not to work on. Code in
`src-tauri/src/upstream.rs` and `src/components/UpstreamView.tsx`, deliberately
apart from `scan.rs` and `lib/tauri.ts`:

- **Each clone is expected to match its upstream exactly.** The flags say how
  it differs from that: `N behind` (a fast-forward away), `diverged` /
  `N local` (no fast-forward, usually an upstream force-push), `N edited` /
  `N untracked`, plus the states `detached` and `inactive`. None of the main
  tab's identity checks apply. `unpinned`, the account check and the
  visibility probe are about pushing, and nothing is pushed from here.
- **Permission bits are ignored when counting edits** (`-c core.fileMode=false`
  on that one `status` call, never written to the repo's config). Trees copied
  between drives come back with every mode changed and no content changed.
  Counting those would mark nearly every clone as edited.
- **Discovery is `root/category/clone`**, plus `root/clone` and
  `root/category/sub/clone` (shown as `sub/clone`). Never deeper, and never
  inside a repository.
- **Activity is read off the upstream ref, not HEAD.** A clone 900 commits
  behind has an old HEAD and a very live project.
- **It still never writes.** The tab shows what is behind. It does not
  fast-forward, and no command should be added that does.

## Planned

[`BACKLOG.md`](BACKLOG.md) holds the open design question: a CI-status or
release-artifacts column, either of which would be gtrack's **first network
call beyond git**. Read it before adding one — the constraints there (explicit
not implicit, staleness stated, no tokens in the process) are the reasons the
tool is worth using, not preferences.

Also parked, not yet in the backlog: the `retired` list grows without bound by
design, and a flat render stops being scannable somewhere past ~25 entries. The
fix is a rendering change — search for lookup-by-name, grouping by year of
`removed` for browsing — never pruning the data to fit the screen. Every entry
already carries `removed`, so either can be added later with no migration.

## Not here

Machine-local paths, server addresses, credentials and per-box ops belong in a
machine-local `CLAUDE.md`, never in this file. **This repo is public.**
