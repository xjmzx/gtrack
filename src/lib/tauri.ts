// Typed wrappers around the Rust commands in src-tauri/src/lib.rs.
//
// gtrack is a reader. Nothing here mutates a repository — `scanRepos` runs
// git queries, and its only side effect, when `fetch` is true, is updating
// remote-tracking refs.

import { invoke } from "@tauri-apps/api/core";

export type RemoteKind = "ssh-alias" | "ssh" | "https" | "nostr" | "none";

/** Whether GitHub shows the repository to someone not signed in. Measured only
 *  after a successful fetch; `null` is unknown and is never drawn as either. */
export type Visibility = "public" | "private";

/** The account check's result. A pass is reported only after a successful
 *  fetch; `null` means no check was made, never "fine". */
export type AccountCheck = "owner" | "other";

export interface Versions {
  package: string | null;
  cargo: string | null;
  tauri: string | null;
  /** package-lock.json. `npm version` keeps it in step; a hand-edit does not. */
  lock: string | null;
  /** False when two files that both declare a version disagree. */
  agree: boolean;
}

export interface RepoStatus {
  name: string;
  path: string;
  group: string;
  branch: string | null;
  upstream: string | null;
  remote: string | null;
  remoteKind: RemoteKind;
  ahead: number;
  behind: number;
  dirty: number;
  /** Whether ahead/behind were computed against freshly fetched refs. */
  fetched: boolean;
  fetchError: string | null;
  /** Not a flag, deliberately: every flag feeds `bucket`, and an unrecognised
   *  one lands in `dirty`. Private is a choice, not something to act on. */
  visibility: Visibility | null;
  versions: Versions;
  latestTag: string | null;
  tagDate: string | null;
  commitsSinceTag: number | null;
  locks: string[];
  /** Local tags the tracked remote lacks. Checked only after a successful
   *  fetch, so empty means "none" or "not checked" — the banner says which. */
  unpushedTags: string[];
  /** On a grasp mirror, the minor release its GitHub twin has and it does not.
   *  Not a flag, for the reason `visibility` is not: the row is `no push` by
   *  rule, and `bucket` must keep reading it as held. */
  due: string | null;
  account: AccountCheck | null;
  /** The account the key belongs to, when known: the owner on a pass, the
   *  other account on a mismatch if this scan saw its keys. */
  authenticatesAs: string | null;
  flags: string[];
  /** Named in the config's `archived` list — the only kind of archive the
   *  window can undo. A repo with no remote is an archive derived from disk. */
  declaredArchive: boolean;
}

export interface Group {
  label: string;
  repos: string[];
}

export interface Root {
  path: string;
  /** Heading for repos this root's named groups don't claim. Explicit rather
   *  than derived from the directory name, because the same collection lives
   *  at different paths on different machines. */
  label: string | null;
  /** Holds nostr mirrors: every repo files under this root and is `no push`. */
  mirror: boolean;
}

/** A repository deleted on purpose, and what it was.
 *
 *  The only thing gtrack describes that it cannot scan — every other row
 *  measures something on disk. It exists because deletion alone does not
 *  answer the question that made this tool: a dead end removed is cheaper to
 *  store but no easier to identify later, when its name still turns up in a
 *  deploy note with nothing behind it. */
export interface Tombstone {
  name: string;
  /** ISO date. Optional, so an already-deleted backlog can still be written. */
  removed: string | null;
  /** What it was, and where anything worth keeping survives. */
  note: string | null;
}

export interface Config {
  roots: Root[];
  groups: Group[];
  /** Repos retired on purpose. A repo with no remote is *derived* to be an
   *  archive; this is the other half — one whose remote still exists but has
   *  been retired, which nothing on disk could reveal. */
  archived: string[];
  /** Repos deleted on purpose, kept as notes rather than trees. */
  retired: Tombstone[];
  /** Repos that must not be pushed. Serialised snake_case, unlike RepoStatus:
   *  Config has no rename_all on the Rust side. */
  no_push: string[];
}

export const loadConfig = () => invoke<Config>("load_config");
export const saveConfig = (cfg: Config) => invoke<void>("save_config", { cfg });
export const scanRepos = (fetch: boolean) => invoke<RepoStatus[]>("scan_repos", { fetch });
/** One repository. Refused by Rust for any path the configured roots do not hold. */
export const scanRepo = (path: string, fetch: boolean) => invoke<RepoStatus>("scan_repo", { path, fetch });

/** What the archive toggle changed: the declaration, and the flag now in the
 *  archive slot (`archive`, `no upstream`, or nothing). Worked out in Rust. */
export interface ArchiveSlot {
  declaredArchive: boolean;
  flag: string | null;
}

/** Declare a repo archived in gtrack.json, or take it back. Writes gtrack's own
 *  config — only its `archived` list — and never the repository. */
export const setArchived = (path: string, archived: boolean) =>
  invoke<ArchiveSlot>("set_archived", { path, archived });

/** The flags that can sit in the archive slot, which Rust places after these. */
const SLOT_FLAGS = ["archive", "no upstream"];
const AHEAD_OF_SLOT = ["no push", "stale lock"];

/** A row with its archive slot replaced, everything else kept as measured.
 *
 *  The toggle splices one flag rather than rescanning: a rescan without a
 *  fetch would drop what the last fetch found (an orphan, another account),
 *  and fetching to answer a toggle would be the implicit fetch this tool
 *  refuses. The flag itself comes from Rust; this only puts it in place. */
export function withArchiveSlot(r: RepoStatus, slot: ArchiveSlot): RepoStatus {
  const rest = r.flags.filter((f) => !SLOT_FLAGS.includes(f));
  let at = 0;
  while (at < rest.length && AHEAD_OF_SLOT.includes(rest[at])) at++;
  const flags = slot.flag ? [...rest.slice(0, at), slot.flag, ...rest.slice(at)] : rest;
  return { ...r, flags, declaredArchive: slot.declaredArchive };
}

/** Which of three lenses a repo falls under.
 *
 *  The split matters for how it reads: `dirty` is work you did and can finish
 *  — uncommitted changes, unpushed commits, commits behind. `config` is the
 *  setup being wrong in a way that will bite later: a remote that 403s, a lock
 *  blocking every write, three version files disagreeing. Showing both as one
 *  undifferentiated red count made a tidy machine look alarming.
 *
 *  Derived from the flags Rust already computed, deliberately. Recomputing the
 *  same judgement in TypeScript is what let a serialisation bug colour broken
 *  repos green while their flags said otherwise. */
export type Bucket = "clean" | "dirty" | "config" | "archive" | "unpinned" | "hold";

/** Things that are actually broken, and stay red.
 *
 *  `unpinned` is deliberately not among them. A remote that does not name the
 *  account it authenticates as fetches perfectly well and usually pushes fine
 *  too — it only bites on a machine with several identities, and then only on
 *  a write. Red made a tidy machine read as an emergency over a URL form. */
const CONFIG_FLAGS = new Set([
  "stale lock",
  "no upstream",
  // Both halves of what used to be one flag. `orphan` is red for a different
  // reason than the others: nothing is broken, a decision is missing — either
  // drop the remote and keep it as an archive, or delete it and leave a
  // tombstone. It stays red until one of those is made, which is the point.
  "orphan",
  "unreachable",
  // A pinned remote whose one key belongs to a different account than the
  // repository's owner. Red, unlike `unpinned`: that flag says a push *might*
  // land on the wrong identity, and this one says it *will*.
  "other account",
  "version mismatch",
]);

export function bucket(r: RepoStatus): Bucket {
  // Config first: an archive or an unpinned remote with a stale lock or
  // disagreeing version files still has a fault worth the red. Only otherwise
  // sound ones reach their own bucket — those flags describe how a repo is
  // set up, not that something is wrong with it.
  if (r.flags.some((f) => CONFIG_FLAGS.has(f))) return "config";
  // Above every other settled state, and above `dirty` in particular. A held
  // repo very often *is* carrying unpushed commits — that is the situation the
  // declaration exists for — and letting the amber win would put the row back
  // among the things that look like chores, which is the whole thing being
  // undone. Below `config` all the same: a stale lock on a held repo is still
  // a stale lock, and nothing about not pushing it makes that less true.
  if (r.flags.includes("no push")) return "hold";
  if (r.flags.includes("archive")) return "archive";
  // Above `dirty`, as it was when this counted as config: a remote protocol
  // persists until someone changes it, where uncommitted work turns over daily.
  if (r.flags.includes("unpinned")) return "unpinned";
  return r.flags.length > 0 ? "dirty" : "clean";
}

export type Severity = "alert" | "warn" | "ok" | "archive" | "unpinned" | "hold";

export function severity(r: RepoStatus): Severity {
  const b = bucket(r);
  switch (b) {
    case "config":
      return "alert";
    case "dirty":
      return "warn";
    case "archive":
      return "archive";
    case "unpinned":
      return "unpinned";
    case "hold":
      return "hold";
    default:
      return "ok";
  }
}

export type Filter = "all" | "clean" | "dirty" | "unpinned" | "archive" | "hold";

export function matches(r: RepoStatus, f: Filter): boolean {
  switch (f) {
    case "all":
      return true;
    case "unpinned":
      // The flag, not the remote kind: `unpinned` covers https *and* bare
      // git@github.com, and duplicating that judgement here is what let a
      // serialisation bug disagree with the flags once already.
      return r.flags.includes("unpinned");
    case "archive":
      // The flag, not the bucket: an archive that also has a fault sits in
      // `config`, and hiding it from its own lens would be the wrong answer.
      return r.flags.includes("archive");
    case "hold":
      // The flag again, for the reason the two above give: a held repo with a
      // stale lock belongs in `config`, and its own lens must still find it.
      return r.flags.includes("no push");
    default:
      return bucket(r) === f;
  }
}

export interface Counts {
  clean: number;
  dirty: number;
  config: number;
  archive: number;
  unpinned: number;
  hold: number;
}

export function counts(rows: RepoStatus[]): Counts {
  const c: Counts = { clean: 0, dirty: 0, config: 0, archive: 0, unpinned: 0, hold: 0 };
  for (const r of rows) c[bucket(r)]++;
  return c;
}

/** The worst state present in a set of repos — the group indicator's colour.
 *
 *  Rolls up `severity` rather than re-reading flags. Same reason `bucket` is
 *  derived from what Rust computed: one judgement made in one place, so a
 *  closed group can never claim a colour the rows inside it disagree with.
 *
 *  The rank is by what the colour should make you do. `alert` is a fault and
 *  `warn` is work that can still be lost, so both outrank `unpinned` — a
 *  durable property of a remote that bites only on a write, and never on the
 *  machine that has one identity. `archive` sits directly above `ok`: it is
 *  settled, not pending, and takes grey over green only because a group
 *  holding one is not in fact all clean. It is the one tone here that asks for
 *  nothing, which is why it must not outrank the three that do.
 *
 *  `hold` sits directly under `alert`, above the amber. Every other tone here
 *  marks something you might do; `hold` marks something you must not, and a
 *  caution that sorts below routine work can be masked by it in exactly the
 *  mixed group where it needed saying.
 *
 *  An empty set rolls up to `ok`. Nothing renders it — a group exists because
 *  it has rows — but the alternative is a partial function for no gain.
 *
 *  A `Record`, not an array, and that is the whole point. This was
 *  `readonly Severity[]`, which does not have to list every member of the
 *  union — so adding `hold` to `Severity` left the rank behind, `indexOf`
 *  answered -1, `Math.min` took it, and `SEVERITY_RANK[-1]` handed the group
 *  dot an `undefined` severity to look up. A blank window, and a clean
 *  typecheck. Keyed this way the compiler refuses a missing variant, so the
 *  next tone added cannot repeat it. */
const SEVERITY_RANK: Record<Severity, number> = {
  alert: 0,
  hold: 1,
  warn: 2,
  unpinned: 3,
  ok: 4,
  // Below `ok`, not above it. An archive is a settled decision, not a finding,
  // so it must not tint a group: one retired repo among thirty clean ones
  // turned the whole identity's dot grey, which read as "this group is
  // archived". Grey now means every row in the group is.
  archive: 5,
};

export function groupSeverity(rows: RepoStatus[]): Severity {
  if (rows.length === 0) return "ok";
  let worst: Severity = severity(rows[0]);
  for (const r of rows) {
    const s = severity(r);
    if (SEVERITY_RANK[s] < SEVERITY_RANK[worst]) worst = s;
  }
  return worst;
}
