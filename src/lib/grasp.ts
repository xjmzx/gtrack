// Where a push to a `nostr://` remote lands, read from the remote itself.
//
// No network and no resolving: everything shown is written in the URL. An
// address given as a NIP-05 name or a domain names no npub, and looking one up
// would be a claim about today's answer rather than about this remote, so it
// is shown as written.

import type { RepoStatus } from "./tauri";

export interface GraspAddress {
  /** An npub, or whatever name the URL uses in its place. */
  id: string;
  /** The grasp server or relay hint, without its scheme. `null` when the URL
   *  names none. */
  server: string | null;
}

/** The forms git-remote-nostr accepts:
 *
 *    nostr://<npub>/<repo>
 *    nostr://<npub>/<server>/<repo>
 *    nostr://<user>@<domain>/<repo>
 *    nostr://<domain>/<path to repo>
 *
 *  Only an npub is followed by a server. In the domain form the segments
 *  between are part of the path, and reading one as a server would be wrong. */
export function graspAddress(remote: string | null): GraspAddress | null {
  const m = /^nostr:\/\/([^/]+)\/(.+)$/.exec(remote ?? "");
  if (!m) return null;
  const id = m[1];
  const parts = m[2].split("/").filter(Boolean);
  if (!id.startsWith("npub1") || parts.length < 2) return { id, server: null };
  return { id, server: bare(parts[parts.length - 2]) };
}

/** A relay hint may be a whole URL, percent-encoded to fit in one segment. */
function bare(segment: string): string {
  let s = segment;
  try {
    s = decodeURIComponent(segment);
  } catch {
    // Not an encoding after all; show it as written.
  }
  return s.replace(/^wss?:\/\//, "").replace(/\/$/, "");
}

/** `npub12rduqx…dzc5`. Anything that is not an npub is short enough already. */
export function shortId(id: string): string {
  return id.startsWith("npub1") && id.length > 20 ? `${id.slice(0, 12)}…${id.slice(-4)}` : id;
}

const same = (a: GraspAddress, b: GraspAddress) => a.id === b.id && a.server === b.server;

/** The address a group's heading can speak for: the commonest among its repos,
 *  or `null` unless every repo in it is on a `nostr://` remote — a heading over
 *  a mixed group would claim the address for the GitHub rows too.
 *
 *  Takes the whole group, not the filtered rows, or the heading would change
 *  its answer with the filter. */
export function groupAddress(rows: RepoStatus[]): GraspAddress | null {
  const seen: { a: GraspAddress; n: number }[] = [];
  for (const r of rows) {
    const a = graspAddress(r.remote);
    if (!a) return null;
    const hit = seen.find((s) => same(s.a, a));
    if (hit) hit.n++;
    else seen.push({ a, n: 1 });
  }
  return seen.reduce<{ a: GraspAddress; n: number } | null>((best, s) => (best && best.n >= s.n ? best : s), null)?.a ?? null;
}

/** What a row has to say for itself: its address where that differs from the
 *  heading's, and only the part that differs. `null` when the heading covers
 *  it, or when it is not a grasp repo at all. */
export function rowAddress(r: RepoStatus, heading: GraspAddress | null): GraspAddress | null {
  const a = graspAddress(r.remote);
  if (!a || (heading && same(a, heading))) return null;
  return { id: a.id, server: heading && a.server === heading.server ? null : a.server };
}
