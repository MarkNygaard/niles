import { describe, expect, it } from "vitest";
import { artifactOf, menuLayout, ownFrom, withArtifact, withoutArtifact } from "./menu";

const ids = (items: { id: string }[]) => items.map((i) => i.id);

describe("menuLayout", () => {
  it("puts Settings, Automations and Skills in the avatar menu and the rest at the bottom at first", () => {
    const layout = menuLayout({});
    expect(ids(layout.avatar)).toEqual(["settings", "automations", "skills"]);
    expect(ids(layout.main)).toEqual(["groceries", "chat", "media"]);
  });

  it("follows both arrangements", () => {
    const layout = menuLayout({
      menu: { avatar: ["automations", "chat", "settings"], order: ["media", "groceries"] },
    });
    expect(ids(layout.avatar)).toEqual(["automations", "chat", "settings", "skills"]);
    expect(ids(layout.main)).toEqual(["media", "groceries"]);
  });

  it("puts an entry neither names at the end of the main navigation", () => {
    // A page added later has to turn up somewhere.
    const layout = menuLayout({ menu: { avatar: [], order: ["chat"] } });
    expect(ids(layout.main)).toEqual(["chat", "groceries", "media", "settings"]);
  });

  it("puts Automations at the end of the avatar menu while neither names it", () => {
    // A menu arranged before the page existed gains no tab for it.
    const layout = menuLayout({
      menu: { avatar: ["chat", "settings"], order: ["media", "groceries"] },
    });
    expect(ids(layout.avatar)).toEqual(["chat", "settings", "automations", "skills"]);
    expect(ids(layout.main)).not.toContain("automations");
    expect(ids(layout.main)).not.toContain("skills");
  });

  it("keeps Skills where it was put, and hides it like any other entry", () => {
    const main = menuLayout({ menu: { order: ["skills", "chat"], hidden: ["skills"] } });
    expect(ids(main.main).slice(0, 2)).toEqual(["skills", "chat"]);
    expect(ids(main.avatar)).not.toContain("skills");
    expect(main.main.find((m) => m.id === "skills")!.hidden).toBe(true);
  });

  it("keeps Automations where it was put", () => {
    const main = menuLayout({ menu: { avatar: ["settings"], order: ["automations", "chat"] } });
    expect(ids(main.avatar)).toEqual(["settings", "skills"]);
    expect(ids(main.main).slice(0, 2)).toEqual(["automations", "chat"]);
    const avatar = menuLayout({ menu: { avatar: ["automations", "settings"] } });
    expect(ids(avatar.avatar)).toEqual(["automations", "settings", "skills"]);
  });

  it("hides Automations like any other entry", () => {
    const layout = menuLayout({ menu: { hidden: ["automations"] } });
    expect(layout.avatar.find((m) => m.id === "automations")!.hidden).toBe(true);
  });

  it("ignores names it does not know and names given twice", () => {
    const layout = menuLayout({ menu: { avatar: ["me", "settings", "settings", 3] } });
    expect(ids(layout.avatar)).toEqual(["settings", "automations", "skills"]);
  });

  it("hides what is hidden, but never Settings", () => {
    const layout = menuLayout({ menu: { hidden: ["groceries", "settings"] } });
    expect(layout.main.find((m) => m.id === "groceries")!.hidden).toBe(true);
    expect(layout.avatar.find((m) => m.id === "settings")!.hidden).toBe(false);
  });

  it("shows Media while something plays, unless told otherwise", () => {
    const media = (effective: unknown, playing?: boolean) =>
      menuLayout(effective, playing).main.find((m) => m.id === "media")!.hidden;
    expect(media({}, false)).toBe(true);
    expect(media({}, true)).toBe(false);
    expect(media({ menu: { media: "always" } }, false)).toBe(false);
    expect(media({ menu: { media: "never" } }, true)).toBe(true);
    // Settings lists it whatever plays.
    expect(media({}, undefined)).toBe(false);
  });
});

describe("a plugin's pages in the menu", () => {
  const pages = ["spotprice.electricity"];

  it("join the main navigation after the arranged entries", () => {
    const layout = menuLayout({ menu: { order: ["chat"] } }, undefined, pages);
    expect(ids(layout.main).at(-1)).toBe("spotprice.electricity");
  });

  it("move and hide like the built-in ones", () => {
    const layout = menuLayout(
      {
        menu: {
          avatar: ["spotprice.electricity", "settings"],
          hidden: ["spotprice.electricity"],
        },
      },
      undefined,
      pages,
    );
    expect(ids(layout.avatar)[0]).toBe("spotprice.electricity");
    expect(layout.avatar[0].hidden).toBe(true);
    expect(ids(layout.main)).not.toContain("spotprice.electricity");
  });

  it("are left out once their plugin is not installed", () => {
    const layout = menuLayout({ menu: { order: ["spotprice.electricity", "chat"] } });
    expect([...ids(layout.main), ...ids(layout.avatar)]).not.toContain("spotprice.electricity");
  });

  it("follows a person's own menu in place of the household's", () => {
    const layout = menuLayout(
      { menu: { avatar: ["settings"], order: ["chat"] } },
      undefined,
      [],
      { menu: { avatar: ["chat", "settings"], main: ["groceries"], hidden: ["groceries"] }, artifacts: [] },
    );
    expect(ids(layout.avatar)).toEqual(["chat", "settings", "automations", "skills"]);
    expect(ids(layout.main)[0]).toBe("groceries");
    expect(layout.main[0].hidden).toBe(true);
  });

  it("shows the artifacts on a person's own menu that they can still open", () => {
    const layout = menuLayout({}, undefined, [], {
      menu: { avatar: ["settings", "artifact:12", "artifact:13"], main: ["artifact:14"], hidden: [] },
      artifacts: [12, 14],
    });
    expect(ids(layout.avatar)).toContain("artifact:12");
    expect(ids(layout.avatar)).not.toContain("artifact:13");
    expect(ids(layout.main)[0]).toBe("artifact:14");
  });

  it("takes no artifact from the household's menu", () => {
    const layout = menuLayout({ menu: { order: ["artifact:12"] } });
    expect(ids(layout.main)).not.toContain("artifact:12");
  });

  it("lets a person's own menu hide Media, and keeps the household's rule for when it shows", () => {
    const own = (hidden: string[]) => ({
      menu: { avatar: ["settings"], main: ["media"], hidden },
      artifacts: [],
    });
    expect(menuLayout({ menu: { media: "always" } }, false, [], own(["media"])).main[0].hidden).toBe(true);
    expect(menuLayout({ menu: { media: "always" } }, false, [], own([])).main[0].hidden).toBe(false);
    expect(menuLayout({}, false, [], own([])).main[0].hidden).toBe(true);
  });
});

describe("artifactOf", () => {
  it("reads the artifact an entry names", () => {
    expect(artifactOf("artifact:12")).toBe(12);
    expect(artifactOf("artifact:0")).toBeUndefined();
    expect(artifactOf("chat")).toBeUndefined();
  });
});

describe("a person's own menu", () => {
  it("starts as a copy of the menus as they are, without Media's rule", () => {
    const layout = menuLayout({ menu: { hidden: ["groceries"] } }, false);
    expect(ownFrom(layout)).toEqual({
      avatar: ["settings", "automations", "skills"],
      main: ["groceries", "chat", "media"],
      hidden: ["groceries"],
    });
  });

  it("takes an artifact at the end of the avatar menu, once", () => {
    const menu = { avatar: ["settings"], main: ["chat"], hidden: [] };
    const added = withArtifact(menu, 12);
    expect(added.avatar).toEqual(["settings", "artifact:12"]);
    expect(withArtifact(added, 12)).toBe(added);
    expect(withArtifact({ ...menu, main: ["artifact:12"] }, 12).avatar).toEqual(["settings"]);
  });

  it("lets an artifact go from wherever it is", () => {
    const menu = { avatar: ["artifact:12"], main: ["chat"], hidden: ["artifact:12"] };
    expect(withoutArtifact(menu, 12)).toEqual({ avatar: [], main: ["chat"], hidden: [] });
  });
});
