import { describe, expect, it } from "vitest";
import { account, splitArchived } from "./archived";
import { withArchiveSlot, type RepoStatus } from "./tauri";

const repo = (path: string, flags: string[] = []) =>
  ({ path, name: path.split("/").pop(), flags, declaredArchive: flags.includes("archive") }) as RepoStatus;

describe("splitArchived", () => {
  it("takes archives out of the live list whatever else they carry", () => {
    const rows = [
      repo("/g/b/zed", ["archive"]),
      repo("/g/a/live", ["2 unpushed"]),
      repo("/g/a/locked", ["stale lock", "archive"]),
      repo("/g/a/ahead", ["archive", "14 unpushed"]),
      repo("/g/n/held", ["no push", "archive"]),
    ];
    const { live, archived } = splitArchived(rows);
    expect(live.map((r) => r.name)).toEqual(["live"]);
    expect(archived.map((r) => r.name)).toEqual(["ahead", "locked", "zed", "held"]);
  });

  it("loses no repo and repeats none", () => {
    const rows = [repo("/g/a/x"), repo("/g/b/x", ["archive"]), repo("/g/b/y")];
    const { live, archived } = splitArchived(rows);
    expect([...live, ...archived]).toHaveLength(rows.length);
  });

  it("follows the toggle both ways", () => {
    const r = repo("/g/a/x", ["1 unpushed"]);
    const put = withArchiveSlot(r, { declaredArchive: true, flag: "archive" });
    expect(splitArchived([put]).archived).toHaveLength(1);
    const back = withArchiveSlot(put, { declaredArchive: false, flag: null });
    expect(splitArchived([back]).live).toEqual([r]);
  });
});

describe("account", () => {
  it("is the folder the repo sits in, on every platform", () => {
    expect(account("/home/test/code_gh/adjmx/app")).toBe("adjmx");
    expect(account("C:\\code_gh\\xjmzx\\app")).toBe("xjmzx");
    expect(account("app")).toBeNull();
  });
});
