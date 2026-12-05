import { afterEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { ArtifactMenu } from "@/components/ArtifactMenu";
import { api } from "@/lib/api";
import type { ArtifactDetail, OwnMenu, OwnMenuView } from "@/lib/api";

const NOW = new Date().toISOString();

const THAILAND: ArtifactDetail = {
  id: 12,
  kind: "document",
  title: "Thailand trip",
  summary: "",
  pinned: false,
  archived: false,
  notify: true,
  status: "ready",
  status_text: null,
  error: null,
  created_at: NOW,
  updated_at: NOW,
  current_revision: 1,
  preview: { lines: [] },
  content: { markdown: "# Thailand" },
  revisions: [],
};

function show(view: OwnMenuView) {
  vi.spyOn(api, "ownMenu").mockResolvedValue(view);
  vi.spyOn(api, "getConfig").mockResolvedValue({ effective: {} } as Awaited<
    ReturnType<typeof api.getConfig>
  >);
  vi.spyOn(api, "plugins").mockResolvedValue([]);
  vi.spyOn(api, "artifacts").mockResolvedValue({ artifacts: [THAILAND], assistant: null });
  const set = vi
    .spyOn(api, "setOwnMenu")
    .mockImplementation(async (menu: OwnMenu) => ({ menu, kept: true }));
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <ArtifactMenu artifact={THAILAND} content={THAILAND.content} />
    </QueryClientProvider>,
  );
  fireEvent.click(screen.getByRole("button", { name: "Share and download" }));
  return set;
}

describe("ArtifactMenu", () => {
  afterEach(() => vi.restoreAllMocks());

  it("puts the artifact at the end of the avatar menu, copying everyone's menu the first time", async () => {
    const set = show({ menu: null, kept: true });
    const add = await screen.findByRole("menuitem", { name: "Add to menu" });
    await waitFor(() => expect(add).not.toHaveAttribute("aria-disabled", "true"));
    fireEvent.click(add);
    await waitFor(() => expect(set).toHaveBeenCalled());
    const menu = set.mock.calls[0][0];
    expect(menu.avatar.at(-1)).toBe("artifact:12");
    expect(menu.avatar).toContain("settings");
    expect(menu.main).toContain("chat");
  });

  it("takes it off again", async () => {
    const set = show({
      menu: { avatar: ["settings", "artifact:12"], main: ["chat"], hidden: [] },
      kept: true,
    });
    const remove = await screen.findByRole("menuitem", { name: "Remove from menu" });
    await waitFor(() => expect(remove).not.toHaveAttribute("aria-disabled", "true"));

    fireEvent.click(remove);
    await waitFor(() => expect(set).toHaveBeenCalled());
    expect(set.mock.calls[0][0]).toEqual({ avatar: ["settings"], main: ["chat"], hidden: [] });
  });

  it("offers no menu without a database", async () => {
    show({ menu: null, kept: false });
    await screen.findByRole("menuitem", { name: "Copy" });
    expect(screen.queryByRole("menuitem", { name: "Add to menu" })).toBeNull();
  });
});
