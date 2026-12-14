// The archived section: which repos belong in it, and where each one lives.
//
// Three stages, and the list says which is which. A live repo sits in its
// group. An archived one is finished but still on disk, exactly where it was,
// and lists at the bottom. A retired one is gone, and is a note.

import type { RepoStatus } from "./tauri";

/** Declared in gtrack.json or derived from having no remote. Read from the flag
 *  rather than from `bucket`: an archive with a stale lock buckets as a fault,
 *  and must go red in this section, not back among the live repos. */
export const isArchived = (r: RepoStatus): boolean => r.flags.includes("archive");

/** The folder a repo sits in, which on these machines names its account. Its
 *  group no longer says so once it has left for the archived section. */
export function account(path: string): string | null {
  const parts = path.split(/[\\/]/).filter(Boolean);
  return parts.length > 1 ? parts[parts.length - 2] : null;
}

/** Live and archived, each in the order given; archived then by account and
 *  name, so one account's repos sit together. */
export function splitArchived(rows: RepoStatus[]): { live: RepoStatus[]; archived: RepoStatus[] } {
  const key = (r: RepoStatus) => account(r.path) ?? "";
  return {
    live: rows.filter((r) => !isArchived(r)),
    archived: rows
      .filter(isArchived)
      .sort((a, b) => key(a).localeCompare(key(b)) || a.name.localeCompare(b.name)),
  };
}
