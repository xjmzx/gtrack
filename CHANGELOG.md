# Changelog

## v0.1.22

- **An archived section.** Archived repos leave their groups and list together
  at the bottom, above `retired`, closed by default. Archived means finished
  and still on disk; retired means the folder is gone. Each row names the
  account folder it sits in. Nothing moves on disk, and existing configs need
  no change. The headless scanner lists them the same way.
- **Archiving a repo no longer takes its namesake with it.** Where another root
  holds a repo of the same name, such as a nostr mirror, the toggle now writes
  `root/name` instead of the bare name, which claimed both.

## v0.1.21

- **Where a grasp push lands, on the group heading.** A group whose repos are
  all on `nostr://` remotes shows their npub, shortened, and the server. Hover
  for the npub in full, click to copy it. A repo whose address differs from the
  heading's shows its own. Read from the remote, so it needs no network.
- **A grasp mirror says when it is due.** `0.9.0 due` marks a mirror whose
  GitHub checkout has a minor release the mirror lacks, and the heading counts
  them, closed or open. Patches and betas do not count. After a fetch it also
  catches a release whose commits arrived and whose tag did not. Both sides are
  read as of their last fetch.
- **Unpushed work on an archive is grey, not amber.** An archived repo cannot
  take a push, so `14 unpushed` there is a fact and not a chore. It is still
  shown, because those commits may exist nowhere else. Uncommitted edits on an
  archive stay amber.

## v0.1.20

- **A root can be a mirror folder, and then the folder decides.** Every repo in
  a root marked `"mirror": true` is listed under that root's heading and is
  `no push`, whatever its name. Groups match on the name alone, so a nostr
  mirror of `ndisc` used to sit in `n-suite` beside the GitHub checkout.
- **`~/code_ngit` is a default root**, as `ngit`, and a mirror folder. A
  machine with that folder needs no config for it. A config that lists `roots`
  replaces the defaults, so it has to include the folder with `"mirror": true`,
  or drop `roots`.
- `nid` joins the `n-suite` group.

## v0.1.19

- **`archived` and `no_push` entries can name one root.** `ngit/ndisc` applies
  only to the `ndisc` under the root labelled `ngit`, so a GitHub checkout and
  its nostr mirror can share a name and still get different decisions. A bare
  name keeps meaning every root, so existing configs are unchanged.
  Un-archiving a row also clears its root's qualified entry.

## v0.1.18

- **A new icon.** The 2026-11-04 export: a red tile, with the second branch
  set dark against it. Every platform's set is regenerated from the one
  master, and the webview favicon is kept in step with it.
- **The window opens at 1100×720**, up from 760×560. The upstream tab's
  header and its longer `category/clone` names needed the room. The minimum
  size is unchanged.
- **The footer no longer says `ndisc suite`.** gtrack takes the suite as a
  starting reference and is not part of it.
- **An upstream tab, for projects you follow rather than develop.** The
  header's new `mine | upstream` switch opens a second list read from
  `upstream.roots` in `gtrack.json` (default `~/code`), grouped by category
  folder. Each clone is expected to match its upstream exactly, so a row shows
  `in sync`, `N behind`, `diverged`, `N edited` / `N untracked`, `detached`
  for a checkout pinned to a tag, and `inactive` when the upstream has had no
  commits for `upstream.inactive_days` (365). Edits ignore permission-only
  changes, so trees copied between drives do not read as edited. The newest
  upstream commit date sits in its own column. Same rules as the main tab:
  read-only, with fetch on request only and its own fetch button. The tab is
  scanned the first time it is opened, not on launch. The headless scanner
  takes `--upstream`.

## v0.1.17

- **Archive a repo from its row.** Hover a row and an archive icon sits beside
  the fetch button; the first click arms it (`archive?`), the second adds the
  repo to the `archived` list in `gtrack.json`. A declared archive shows
  `unarchive?` the same way. Only that list is written — the JSON is edited in
  place, so absent fields keep their defaults, unknown keys and key order
  survive, and a malformed file is refused rather than overwritten. The row
  updates its one archive flag without a rescan or a fetch. A repo with no
  remote has no toggle: it is an archive derived from disk.
- **An archive no longer greys its group.** It ranked above `ok` in the group
  roll-up, so one archived repo among thirty clean ones turned a whole
  identity's dot grey. It now ranks below: grey means every repo in the group
  is archived.

## v0.1.15

- **The chrome is achromatic.** gtrack is a co-developed tool rather than a
  project, and its chrome now says so: ground, surfaces, text, the wordmark,
  the version chip and the fetch button are neutral grey and white. Colour is
  spent only where it means something — repo states, `private`, the banners.
  The greys keep the old navy scheme's luma; secondary text sits brighter, as
  a grey needs contrast where the blue-grey had hue. A branch name is grey
  rather than blue, which means *private*.
- **The chips carry the state; the rows no longer do.** Rows lose their state
  tint and keep only zebra banding, now a little stronger. Local-work chips
  (`dirty`, `behind`, `unpushed`) take an amber fill and text, as `clean`
  takes green — mauve on a no-push repo, where that work is expected.
- **Each group is bracketed.** The first and last margin bar of a group have
  their outer corner cut at 45°, a lone repo's both; the retired list too.
- **Group counts are boxed**, each in a faint fill of its own tone with the
  number at full strength, not only the alert count.
- **Fainter type is lifted** — the per-row fetch button (0.18 → 0.55 at rest),
  inactive filter counts, tags, `untagged`, the version chip and the footer.

## v0.1.14

- **A git that cannot run stops the scan instead of describing it.** Every
  git call was read as *no answer* one at a time, so when git itself could not
  start — macOS's `/usr/bin/git` refusing to run until an updated Xcode's
  license was accepted — every repository came back as an untagged, clean
  `archive` and fetch did nothing without an error. `git --version` is now
  asked once before any repository is inspected; on failure the scan (and a
  single-row fetch, and the headless example) reports git's own message in
  the error banner instead of producing rows built from failures.
- **The icon fills 89% of its tile on Linux and Windows**, matching native
  dock icons there instead of Apple's 80.5% grid, which read small beside
  them. macOS keeps Apple's grid.

## v0.1.13

- **A passed account check is shown**, as a small muted-green key beside the
  name whose hover names the account pushes land on. Until now only a failure
  drew anything, so a verified row and a row never checked looked identical.
  A pass is reported only after a successful fetch — a green key beside a red
  `unreachable` would read as reassurance about a repository nothing was
  learned about — and no key means *not verified*, never *fine*. Remembered
  between launches and dimmed until confirmed, like the lock; a later mismatch
  erases the memory rather than leaving a green key beside `other account`.
  The fetch banner counts the keys verified this session.
- **One repository can be fetched on its own**, from a refresh button beside
  its name — very faint at rest so it can be found, full on hover. It runs every fetch-time check — visibility,
  account, tags — and replaces the row in place. Rust refuses any path the
  configured roots do not hold, so the webview cannot point gtrack at an
  arbitrary directory. A single fetch never turns the banner green: it makes
  one row fresher, not the list current, so the banner counts rows fetched
  alone instead, and each such row gives its time on hover. Full and single
  scans are kept from overlapping.
- **A pinned remote is checked against the account that owns the repository.**
  A host alias fixes the key, not the account; an alias pointing at the wrong
  key is pinned, reliably, to the wrong identity. During a fetch, the one key
  the alias names — only when `ssh -G` reports `IdentitiesOnly yes` and a
  single `IdentityFile` — is compared with the keys the owner publishes at
  `github.com/<owner>.keys`. No token, and the private key is never read. A
  mismatch is red `other account`, naming the account the key does belong to
  when the scan saw it. It also outranks `orphan`: GitHub hides a private
  repository from the wrong account in the words it uses for a deleted one.
  An owner that publishes no keys — an organisation — is no evidence either
  way and draws nothing.
- **Local tags the remote does not have are flagged**, as `1 unpushed tag` or
  `N unpushed tags` with the names on hover. Checked with `git ls-remote
  --tags` over the same remote and authentication as the fetch, so private
  repositories need no token; only after a successful fetch, and only for
  trees that have local tags at all.

## v0.1.12

- **Private repositories are marked beside their name with a lock**, in
  `digital` blue. The chip column is hidden below the `md` breakpoint and the
  name never is, so the reminder survives a narrow window. Visibility stays out
  of the margin bar deliberately: that bar is status and nothing else, and the
  group dot rolls it up — a second meaning in the same strip would break both.
- **The `private` chip is blue**, in `unpinned`'s faint-fill form, where it had
  been grey and read as `archive` at a glance.
- **Visibility is remembered between launches.** It is only measured during a
  fetch and gtrack never fetches on its own, so every launch showed no lock at
  all until fetch was clicked. The last answer is kept in localStorage, keyed by
  path and remote URL together, and drawn dimmed until a fetch this session
  confirms it — stale shown as stale, as with ahead/behind. A fetch that cannot
  tell keeps the last answer rather than erasing it.
- **Margin bars no longer run together.** A full-height bar met its
  neighbour's, so a run of same-status rows drew one unbroken stripe. The bar
  is now shorter than its row, which keeps the list's density; the corners
  stay square.
- **Private GitHub repositories carry a `private` chip.** Visibility is not on
  disk, so after a successful fetch gtrack asks GitHub for the repository
  anonymously over https: readable is public, a refused anonymous read is
  private, and any other failure leaves it unknown and undrawn. The request is
  a `git ls-remote` with every credential source switched off — global and
  system config, the repository's own config, helpers, askpass and prompts —
  since one leaking in would make a private repo read as public, and an
  `insteadOf` rewrite would reroute it over ssh. Aliases are recognised by
  resolving them with `ssh -G`, never by name. It is a field beside the flags,
  not a flag: every flag feeds `bucket`, and private is a choice rather than a
  finding.
- **An unpinned remote can no longer produce `orphan`.** GitHub tells an
  account that cannot see a private repository that it does not exist, in the
  same words it uses for a deleted one. A bare `git@github.com:` remote
  authenticates as whichever key ssh-agent offers first, so psync — private,
  and fetched with another account's key — read as deleted. From a remote that
  does not pin its account, *not found* now stays `unreachable`, beside the
  `unpinned` flag whose fix makes the answer trustworthy.
- **jmzx.uk is a group**, beside fizx.uk and upleb.uk.

## v0.1.11

- **Remote helpers resolve in the windowed app.** A remote whose scheme git
  does not speak natively is served by a separate binary —
  `git-remote-<scheme>` — that git looks for on `PATH` and nowhere else, and a
  windowed launch does not inherit the shell's: macOS hands an app started from
  Finder launchd's, `/usr/bin:/bin:/usr/sbin:/sbin` and no more, with a Linux
  `.desktop` launch the same story on a different list. So
  `~/.local/bin/git-remote-nostr` was installed, working, and on `PATH` in
  every terminal on the machine while staying invisible to the window: three
  `nostr://` remotes that `git ls-remote` reached from a shell reported
  `unreachable`, and the headless scanner and the window disagreed about the
  same repositories on the same disk. Nothing separated them but how each was
  started. `git_cmd` now appends the usual user bin directories — appended,
  never prepended, so a `PATH` set deliberately keeps its precedence, and
  missing directories are skipped so the list costs nothing on Windows.
- **A `nostr://` remote is no longer mistaken for an SSH alias.** It had no arm
  in `classify_remote`, so it fell through the `else` and read as
  account-pinning by accident — the reading a host alias earns by naming an
  `IdentityFile`, which that URL does nothing to earn. The npub names the
  repository being announced; the key that signs the push comes from
  `nostr.nsec` in git config, which ngit writes globally unless told otherwise
  and which every repo on the machine then shares. That is `unpinned`, for the
  reason https and bare ssh are. Its hint says so in its own terms rather than
  pointing at a host alias that does not exist for it.
- **A repository can be declared `no_push`.** The third declared decision
  beside `archived` and `retired`, and like them it states an intent no reading
  of the disk could recover. `1 unpushed` is a chore in every other row; on
  these it is expected. The flag leads the list and takes a solid auburn chip —
  the only filled block in the set — because every other flag reports something
  to judge and this one is an instruction. Its bucket sits above `dirty`, so
  routine amber cannot mask it, and below `config`, because a stale lock on a
  held repo is still a stale lock. It has its own filter, matched on the flag,
  so a held repo with a fault still appears under its own lens.
- **The frontend has tests.** `bucket`, `severity` and `groupSeverity` are
  where Rust's flags become a colour, a count and a filter, and they had none:
  `make check` is `tsc && vite build` plus `cargo check`, which proves the code
  compiles and says nothing about what it decides. Adding the `hold` tone to
  `Severity` and not to the rank it is looked up in produced an `undefined`
  severity that the group dot dereferenced, blanking the window — past a green
  typecheck, green `make check`, 26 green Rust tests and a release build. The
  rank is now a `Record<Severity, number>`, which makes that omission a compile
  error, and fifteen vitest cases walk every member of `Severity` and `Bucket`
  rather than picking cases, because the bug was a missing key rather than a
  wrong answer. CI runs them after the typecheck; the release workflow runs
  them before it builds bundles.
- **`install.sh` stopped reassuring you about the gap it was standing next to.**
  Its closing note had the trap right — a Finder launch gets launchd's `PATH` —
  and then said git resolves anyway thanks to the `/usr/bin/git` shim. True of
  the git binary, and silent about the helpers it goes looking for.
- **CI compiles and tests all three platforms before a tag exists**, and does
  it in one `cargo test --all-targets` step rather than check-then-test, which
  was compiling the crate twice for most of every run.

## v0.1.10

- **macOS installs with `./install.sh`, like the rest of the suite.** `make
  install` is the Linux layout — a bare binary in `~/.local/bin` beside a
  `.desktop` entry — which on macOS leaves no `Info.plist`, no icon, no bundle
  identifier and nothing Finder or the Dock will treat as an app. The script
  builds the real `.app` (a full `tauri build`, not the `--no-bundle` one `make
  build` does), installs it to `/Applications` and relaunches. `make install`
  now turns macOS away rather than half-doing it, and `install.sh` refuses to
  run anywhere else, so each platform has exactly one path and it says so.
- **A fresh clone installs its npm deps instead of failing obscurely.** `npm run
  tauri` resolves the CLI out of `node_modules/.bin`, so before `npm install`
  it failed with "tauri: command not found" — which reads as a missing global
  tool rather than the truth. It now checks for the CLI binary itself, not just
  the directory, which also catches a half-finished install.
- **A manual release builds the tag it was asked for.** `workflow_dispatch`
  names a tag to publish, but `actions/checkout` defaults to the branch the run
  started from — so a hand-kicked release built `main` and uploaded those
  artifacts to the tag's release, leaving it holding binaries the tag never
  contained. All three jobs now check out `inputs.tag || github.ref`. Tag pushes
  were never affected; `github.ref` is already the tag there.
- **`rescan` looks like a button.** It was bare text beside `fetch`'s filled
  chip, so the one control that re-reads state *without* touching the network
  did not read as a control at all. It now carries a `surfaceHover` fill and
  `fetch`'s padding — deliberately secondary, since `fetch` keeps the accent.
- **The expand/collapse toggle drops its label.** It spent width on a word its
  own chevrons already say, in the one row where width is worth something. The
  accessible name moved to `aria-label`, because `title` alone is not a
  reliable name.
- **`fetch` joins the mono the rest of the header speaks.** It was the only
  sans element among the version chip, the filter chips and `rescan`, so
  matching moved `fetch` rather than the other four. `font-medium` went with
  it: the accent fill already marks the primary action, and one size, one
  padding and one face is enough.

## v0.1.9

- **A collapsed group now says how bad, not just how much.** Everything opens
  collapsed by design, so the headers are the whole first screen — and they
  carried a breakdown of counts but nothing that ranked them. Finding the one
  repo of 53 that wants attention meant reading seven rows of small tabular
  numbers and knowing which colour each column was. A dot before each chevron
  carries the worst state in the group, which is the one thing a closed list
  can be scanned for. On this machine that is five groups green, one grey and
  one red, and the red is the answer.
- **It sits before the chevron, not out with the counts.** The question the
  colour answers is "does this need opening?", so it belongs next to the
  control that opens it rather than at the far end of the header. The counts
  keep the breakdown; the dot is only the worst of them.
- **The rank is by what the colour should make you do.** `alert` is a fault
  and `warn` is work that can still be lost, so both outrank `unpinned` — a
  durable property of a remote that bites only on a write, and never at all on
  a machine with one identity. `archive` sits directly above `ok`: it is
  settled rather than pending, and takes grey over green only because a group
  holding one is not in fact all clean. It is the one tone here that asks for
  nothing, which is exactly why it must not outrank the three that do.
- **The rollup derives from `severity`, and does not re-read the flags.** Same
  rule that already governs `bucket`: one judgement, made in one place. A
  second reading of the same flags in a second function is what let a
  serialisation bug colour broken repos green while their own flags disagreed,
  and a group dot is the worst possible place to repeat it — it is the summary
  you trust instead of opening the thing it summarises.
- **`retired` takes an indicator too**, though it is not a scanned group. It
  carries the same chevron, and without a dot the chevrons below would sit a
  dot's width off the column above. Grey by default, since a tombstone is the
  settled end of a decision; red only for the on-disk contradiction, which is
  the one thing in that section that wants looking at.

## v0.1.8

- **`clean` is a chip like everything else in its column.** It was bare text
  while every other flag was a pill, so the flags column shifted horizontally
  between rows that had findings and rows that did not — the geometry was the
  inconsistency, not the colour. It now renders through the same `Flag`
  component, which also gives it the tooltip it never had.
- **It keeps the quietest tone in the set** rather than taking equal weight.
  `clean` is the absence of a finding and 46 of 59 rows say it here; a
  full-strength chip on all of them would compete with the rows that actually
  want looking at. Same reasoning that keeps `archive` out of the findings
  count and `unpinned` out of red — a tidy machine should not read as a busy
  one.

## v0.1.7

- **`https remote` becomes `unpinned`, and now catches the other half of the
  same hazard.** The flag matched the protocol, but the protocol was never the
  problem: an `https://` remote resolves through whatever the credential helper
  hands over, and a bare `git@github.com:` resolves through whichever key
  ssh-agent offers first. On a machine with several GitHub identities both can
  push as the wrong account, and neither says so until the commit is sitting on
  the wrong profile. A host alias names an `IdentityFile` and can only ever be
  one account, which is the actual property worth reporting.
- **The tooltip had been right all along.** It already read "prefer an SSH
  alias so GitHub actions run as the right account" — about pinning, not about
  https. The flag name and the match arm were what lagged, which is why 17
  bare-SSH remotes sat unflagged on one machine while the tool reported it
  clean.
- **`pins_account` replaces the protocol comparison** and treats `None` as
  pinned: a repo with no remote is already saying the true thing as `archive`,
  and adding `unpinned` on top would be noise on a settled state.
- **The filter counts the flag, not the remote kind.** The chip previously
  counted `remoteKind === "https"` while the filter matched on something else,
  so widening the flag would have let the chip advertise a number the filter
  then contradicted.

## v0.1.6

- **One root convention, and the defaults now hold it.** The built-in roots
  carried a single machine's layout — `~/code_upleb` and `~/code_vibe` beside
  the `~/code_gh` trees — so a fresh install was right on exactly one box and
  silently scanned nothing on the others. An empty window is the one failure a
  scanner cannot report, because it looks identical to a clean sweep. The
  defaults are now the three identity roots under `~/code_gh`, the same path on
  every platform, relative to that platform's home directory. A machine that
  keeps its checkouts elsewhere costs a symlink; a machine that follows the
  convention costs no configuration at all.
- **The website trees moved from roots to groups.** `fizx.uk` and `upleb.uk`
  were root headings back when they were their own directories. They cannot be
  roots any more and should not have been: `adjmx` holds the fizx.uk sites
  *and* the ledger apps, and a root heading cannot say both. As groups they say
  the true thing — a domain is a set of repositories, not a place on disk — and
  a root heading is left naming what it actually is, a GitHub identity.

## v0.1.5

- **A deleted remote is no longer a dropped connection.** `unreachable`
  carried both, and only one of them can be waited out: a remote answering *no
  such repository* is a durable fact — deleted, renamed, or belonging to an
  account this machine does not authenticate as — where DNS, a refused
  connection or an unloaded key is a condition of the moment. Sharing one flag
  between them hid a real case. The one checkout here whose remote had been
  deleted read as `1 behind`: indistinguishable, on a local scan, from a repo
  that simply owed a pull. It now reads `orphan`. The classification is
  conservative by construction — `unreachable` stays the default and a failure
  is promoted only on a positive match, because a blip mislabelled `orphan` is
  the confident wrong answer this tool exists not to give. The generic
  `could not read from remote repository` that git appends is deliberately not
  a signal: it follows a refused key as readily as a missing repo.
- **`orphan` is unsettled on purpose,** and has exactly two exits. Drop the
  remote and it becomes a derived `archive` — kept deliberately, contents
  living nowhere else. Or delete the tree and leave a tombstone. It stays red
  until one of those is chosen, because what is missing is the decision, not a
  fix.
- **Tombstones: a `retired` list in `gtrack.json`,** beside `archived`. Name,
  optional date, and one line saying what the repo was and where anything worth
  keeping survives. This is the only thing gtrack describes that it cannot
  scan, and the reason it exists is that deletion alone does not answer the
  question the tool was built for — a dead end removed is cheaper to store but
  no easier to identify six months later, when its name still turns up in a
  deploy note with nothing behind it. A few hundred bytes against a repository.
  The date is optional so an already-deleted backlog can still be recorded;
  a tombstone written from memory beats none.
- **A tombstone whose tree is on disk is shown, not resolved.** Either it was
  re-cloned or the note was written ahead of the deletion, and only the person
  who wrote it knows which. The section sits outside the filter row, which
  partitions the scanned set — a category that is by definition not in that set
  would break the arithmetic those counts promise. The headless scanner prints
  the same list, which on a sweep over ssh is the half of the picture no amount
  of looking at the filesystem could give.

## v0.1.4

- **Archives can be declared, not only derived.** A repository with no remote
  is *derived* to be an archive — the evidence is on disk. A repository whose
  remote still exists but has been retired leaves no local evidence at all, so
  it is now declared: an `archived` list of repo names in `gtrack.json`. Asking
  GitHub instead would mean a network call per repository on every scan, for a
  fact that changes perhaps twice a year and is a decision rather than a
  measurement. A declared archive outranks the derived reading; other flags on
  the row are untouched, so a retired repo with uncommitted work still says so.
- **The headless scanner reads the real config.** It built `Config::default()`
  and so reported on configuration the app was not using — a second tool
  wearing the first one's name. It now resolves the same path Tauri does.
  **Run it with `--release`**: a debug build reads `gtrack.dev.json` while the
  installed app reads `gtrack.json`, which is the dev/release split working and
  a good way to confuse yourself.

## v0.1.3

- **Release workflow.** A `v*` tag now builds all three platforms gtrack is
  actually used on: `.deb` + `.AppImage` for Linux x86_64, `.dmg` for macOS
  arm64, `.exe` (NSIS) for Windows x86_64. Three jobs because a Tauri app has
  no cross-compile path between them — each needs its own platform's WebView.
  Linux runs first and owns the release; macOS and Windows depend on it and
  only append their asset, so no two jobs race to create the same release or
  overwrite its notes. The Linux job runs `cargo test` first: a release that
  reported the wrong version for every repository would be worse than none.
  NSIS rather than MSI deliberately — WiX rejects a non-numeric version, so a
  pre-release tag would fail to bundle at all.

## v0.1.2

- **`make version V=x.y.z` bumps all five places at once.** Two in
  `package-lock.json`, one each in `package.json`, `Cargo.toml` and
  `tauri.conf.json`, plus the entry `Cargo.lock` keeps for this crate. Editing
  a subset by hand is the entire failure mode the version check exists to
  catch, so the fix is to stop making it possible rather than only to detect
  it. Also gives `package.json` and `tauri.conf.json` the trailing newline they
  never had.

- **`package-lock.json` joins the version check.** It is a fourth file in the
  same invariant and it drifts more quietly than the others, because `npm
  version` maintains it and a hand-edit does not — v0.1.1 shipped that way, and
  six repositories across the suite turned out to be carrying the same drift,
  one of them four releases behind. The lockfile states its version **twice**,
  at the top level and under `packages[""]`, so both are read: a lockfile
  disagreeing with itself is caught by the same comparison as one disagreeing
  with `package.json`, with no special case. A mismatch now shows the distinct
  values rather than one entry per file, so the two that differ are the two you
  see.

## v0.1.1

Verified on all three platforms: built and installed on macOS, Windows and
Linux from the same tree.

- **An archive is its own state, in grey, and no longer reads as a fault.**
  `no upstream` covered two different things and only one of them is a
  problem. A repository with *no remote at all* is a deliberate local archive —
  a tree kept on purpose after its remote went away, holding the only copy of
  what is in it. A branch that tracks nothing *while a remote exists* is the
  alarming case: work with somewhere to go and no route to it. The first now
  flags as `archive`, greys its own row and takes its own lens and count; the
  second keeps `no upstream` and stays red. Prompted by a real one — a
  276-file channel-backup archive whose GitHub repo had been deleted, which
  the old flag painted as rot.
- **`https remote` is a preference, not an emergency.** It now carries the
  mauve of `track` in the wordmark rather than the red of a fault, with its own
  bucket and a tint faint enough to find but not to alarm. An https remote
  fetches perfectly well and usually pushes; wanting every remote on an SSH
  alias — so GitHub actions run as the right account — is a house rule, and
  red made a tidy machine look like an emergency over a naming choice. The
  things that are genuinely broken keep the red to themselves: `stale lock`,
  `unreachable`, `no upstream` and `version mismatch`.
- **The headless scanner counts archives separately** rather than reporting a
  machine with nothing wrong as having something wrong on every run.
- **Fixed: the desktop entry described nping.** `gtrack.desktop.in` was that
  file with the name and paths swapped, so gtrack installed itself as a "Nostr
  Relay Tester" filed under Network, and searching a launcher for "git" or
  "repo" found nothing. Now `Development;RevisionControl;` with its own
  keywords. Linux-only, and written at install time, so neither of the other
  two platforms could see it.
- **Fixed: `make test` did not exist**, though both the README and CLAUDE.md
  documented it.
- **Windows: git no longer flashes a console window per call**, and `~`
  expands from `USERPROFILE`. A scan is roughly ten git invocations per
  repository, so fifteen checkouts flashed some hundred and fifty windows over
  the app and took focus with every one. `expand()` read `HOME`, which Windows
  does not set for a process launched from Explorer, so the default roots
  resolved to nothing and the window came up empty with nothing to explain
  why. Both are `cfg`-guarded; macOS and Linux are unchanged.

- **Roots carry an explicit label.** A group heading derived from a directory
  name changes per machine — `~/code_upleb` is somewhere else on another box —
  so the same collection of repositories would head up under a different name
  on each install. Labels are now configured; the website trees default to
  reading as their domains (`upleb.uk`, `fizx.uk`) rather than their checkout
  paths. A root written as a bare string, the shape before labels existed,
  still parses and falls back to the directory name.

- **Three lenses instead of one alarm.** The single "show problems" toggle is
  now a segmented filter — `all` / `clean` / `dirty` / `https` — each carrying
  its own count. The split is meaningful, not cosmetic: `dirty` is work you did
  and can finish (uncommitted, unpushed, behind), `config` is the setup being
  wrong in a way that bites later (a remote that 403s, a lock blocking writes,
  three version files disagreeing).
- **Per-group counts are a breakdown, not a warning.** A group of ten with one
  bad remote no longer looks like a group that is entirely broken: clean, local
  work and needs-a-fix are three separate figures in three tones, with only the
  last in red.
- **Fixed: banding stopped mid-screen.** Row tint and zebra now span the full
  window while the columns stay capped, instead of ending at the column cap
  while group headers ran full width — which read as a rendering fault at
  fullscreen.
- **Severity now derives from the flags Rust computed** rather than being
  recomputed in TypeScript from raw fields. Duplicating that judgement across
  the IPC boundary is what let a serialisation bug colour broken repos green
  while their own flags said otherwise.

- **Fixed: every repo reported itself untagged.** `RepoStatus` serialised as
  snake_case while the webview read camelCase, so `latestTag`, `tagDate`,
  `commitsSinceTag`, `remoteKind` and `fetchError` all arrived as `undefined`.
  The rows rendered perfectly well and quietly dropped five fields — and two of
  them feed `severity()`, so https-remote and unreachable repositories were
  being coloured as if they were fine. A test now asserts the wire names
  directly, because nothing else about this fails: it compiles, it serialises,
  it does not error.
- **The status reads as a block of colour.** A 2px border at the window edge
  was easy to miss; rows now carry a solid marker and a whole-row tint when
  they need attention, with zebra striping on the rest.
- **Larger type and columns that sit together.** Repo names and semver strings
  both occupy a narrow, predictable width range, so the columns are fixed
  rather than fractional — letting them stretch only pushed the eye across
  empty space. The list stops widening at 64rem for the same reason.

- **Collapsible groups, collapsed by default.** With fifty-odd checkouts an
  expanded list is a wall, and the tool is used one project at a time. Click a
  group header to open it; the state persists per machine.
- **Collapsing hides detail, never signal.** A closed group still shows how
  many repos it holds and, in alert colour, how many of them need looking at —
  so you never have to open all of them to find out where the problem is.
- **A filter overrides collapse.** Turning on the problems-only view is itself
  a request to see what matched, so it opens what it filters to rather than
  leaving results hidden behind a closed section.
- **Compact throughout.** Default window 760×560 (from 1080×720), minimum
  460×320, tighter rows and a denser header, so it can sit beside something
  else rather than needing a screen of its own. The release column is the
  first thing dropped as the window narrows — it is reference, where the flags
  are the reason to look.

## v0.1.0

First release. A read-only tracker for the git checkouts on this machine.

- **Scans configured roots** and reports, per repository: declared version,
  latest tag with date and commits since, ahead/behind/dirty, and findings.
- **Version agreement across three files.** `package.json`, `Cargo.toml` and
  `tauri.conf.json` must be bumped together; when they disagree the row shows
  every value rather than picking one, because the disagreement *is* the
  finding. Three suite apps were caught on the first run with a stale
  `tauri.conf.json` — the file the running app reports its version from.
- **Staleness is stated, never implied.** Opening scans local refs only and
  labels itself as such. Ahead/behind become authoritative only after an
  explicit Fetch. Un-fetched refs report already-pushed commits as unpushed,
  which is a confident wrong answer and the worst thing this tool could do.
- **Fetches the tracked remote only**, never `--all` — one broken auxiliary
  remote would otherwise fail the whole fetch and mark healthy repos
  unreachable.
- **Detects stale `.git/*.lock` files.** Only zero-byte locks are reported: one
  with content may belong to a live operation, and telling someone to delete a
  file a running git is using would be worse than staying quiet.
- **Flags credential-less `https://` remotes**, which look healthy until a push
  returns 403.
- Grouping is configurable; anything unclaimed falls back to its root directory
  name, so a new checkout appears somewhere sensible with no configuration.
- Debug builds use `gtrack.dev.json`, per the suite convention.
- A headless `cargo run --example scan` runs the same scanner as text, for use
  over ssh.

Read-only throughout: no command writes to a working tree, and the only side
effect in the app is an explicit fetch updating remote-tracking refs.

The app icon is a placeholder — visually distinct so it does not share nping's
mark in a launcher, but pending a proper export.

Tauri 2 + React + Vite + Tailwind. No database, no network beyond git itself.
