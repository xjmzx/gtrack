import { describe, expect, it } from "vitest";
import { graspAddress, groupAddress, rowAddress, shortId } from "./grasp";
import type { RepoStatus } from "./tauri";

const ME = `npub1${"q".repeat(54)}mine`;
const THEM = `npub1${"p".repeat(54)}them`;
const row = (remote: string | null) => ({ remote }) as RepoStatus;

describe("graspAddress", () => {
  it("reads the npub and server of the usual form", () => {
    expect(graspAddress(`nostr://${ME}/git.example.com/app`)).toEqual({ id: ME, server: "git.example.com" });
  });

  it("claims no server the URL does not name", () => {
    expect(graspAddress(`nostr://${ME}/app`)).toEqual({ id: ME, server: null });
    expect(graspAddress("nostr://someone@example.com/app")).toEqual({ id: "someone@example.com", server: null });
    // The domain form: the middle segment is path, not server.
    expect(graspAddress("nostr://example.com/tools/app")).toEqual({ id: "example.com", server: null });
  });

  it("unwraps a relay hint given as a whole URL", () => {
    expect(graspAddress(`nostr://${ME}/wss%3A%2F%2Frelay.example.com/app`)?.server).toBe("relay.example.com");
    expect(graspAddress(`nostr://${ME}/100%/app`)?.server).toBe("100%");
  });

  it("is null for every other remote", () => {
    for (const r of [null, "", "git@alias:o/r.git", "https://github.com/o/r", "nostr://", "nostr://x"]) {
      expect(graspAddress(r)).toBeNull();
    }
  });
});

describe("shortId", () => {
  it("shortens an npub and leaves a name alone", () => {
    expect(shortId(ME)).toBe("npub1qqqqqqq…mine");
    expect(shortId("someone@a-rather-long-domain.example.com")).toBe("someone@a-rather-long-domain.example.com");
  });
});

describe("a group's address", () => {
  const mine = row(`nostr://${ME}/git.example.com/a`);
  const theirs = row(`nostr://${THEM}/git.example.com/b`);
  const elsewhere = row(`nostr://${ME}/other.example.com/c`);

  it("is the commonest one, whatever the order", () => {
    expect(groupAddress([theirs, mine, mine])?.id).toBe(ME);
    expect(groupAddress([mine, mine, theirs])?.id).toBe(ME);
  });

  it("is withheld from a mixed or empty group", () => {
    expect(groupAddress([mine, row("git@alias:o/r.git")])).toBeNull();
    expect(groupAddress([mine, row(null)])).toBeNull();
    expect(groupAddress([])).toBeNull();
  });

  it("leaves a row only what differs from it", () => {
    const heading = groupAddress([mine, mine, theirs, elsewhere]);
    expect(rowAddress(mine, heading)).toBeNull();
    expect(rowAddress(theirs, heading)).toEqual({ id: THEM, server: null });
    expect(rowAddress(elsewhere, heading)).toEqual({ id: ME, server: "other.example.com" });
    // Under a heading that says nothing, a grasp row says it all.
    expect(rowAddress(mine, null)).toEqual({ id: ME, server: "git.example.com" });
    expect(rowAddress(row("git@alias:o/r.git"), heading)).toBeNull();
  });
});
