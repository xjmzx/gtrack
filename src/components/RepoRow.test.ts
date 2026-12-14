import { describe, expect, it } from "vitest";
import { barClip, flagTone } from "./RepoRow";

describe("barClip", () => {
  it("leaves a middle row's bar square", () => {
    expect(barClip(false, false)).toBeUndefined();
  });

  it("cuts only the top of a group's first bar and only the bottom of its last", () => {
    expect(barClip(true, false)).toBe("polygon(0 6px, 100% 0, 100% 100%, 0 100%)");
    expect(barClip(false, true)).toBe("polygon(0 0, 100% 0, 100% 100%, 0 calc(100% - 6px))");
  });

  it("cuts both ends of a lone repo's bar", () => {
    expect(barClip(true, true)).toBe("polygon(0 6px, 100% 0, 100% 100%, 0 calc(100% - 6px))");
  });
});

describe("flagTone", () => {
  it("greys unpushed work on an archive, and only there", () => {
    const grey = flagTone("archive");
    expect(flagTone("14 unpushed", false, true)).toBe(grey);
    expect(flagTone("1 unpushed tag", false, true)).toBe(grey);
    expect(flagTone("2 unpushed tags", false, true)).toBe(grey);
    expect(flagTone("14 unpushed")).toContain("text-warn");
  });

  it("keeps an archive's other findings in their own colour", () => {
    expect(flagTone("3 dirty", false, true)).toContain("text-warn");
    expect(flagTone("stale lock", false, true)).toContain("text-alert");
  });

  it("leaves a held repo's work mauve", () => {
    expect(flagTone("3 unpushed", true, true)).toContain("text-mauve");
  });
});
