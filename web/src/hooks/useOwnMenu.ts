import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "@/lib/api";
import type { OwnMenu } from "@/lib/api";
import { ARTIFACT_LIST } from "@/lib/artifacts";
import type { MenuArtifact } from "@/lib/destinations";
import { artifactEntry, artifactOf, menuLayout, ownFrom, withArtifact, withoutArtifact } from "@/lib/menu";
import type { OwnArrangement } from "@/lib/menu";
import { pluginPages } from "@/lib/plugins";

export const OWN_MENU = ["own-menu"];

/**
 * The signed-in person's own menu: what the menus follow in place of the
 * household's, and the ways to change it.
 *
 * `available` is false while nobody is signed in or there is no database,
 * where there is only the household's menu. Its artifacts are looked up
 * in the person's list, so one deleted or no longer shared drops out;
 * `ready` waits for that list, since a save made before it would drop
 * every artifact on the menu.
 */
export function useOwnMenu(enabled = true) {
  const queryClient = useQueryClient();
  const own = useQuery({ queryKey: OWN_MENU, queryFn: api.ownMenu, enabled, retry: false });
  const menu = own.data?.menu ?? null;
  const holdsArtifacts = Boolean(
    menu && [...menu.avatar, ...menu.main].some((e) => artifactOf(e) !== undefined),
  );
  const list = useQuery({
    queryKey: ARTIFACT_LIST,
    queryFn: api.artifacts,
    enabled: enabled && holdsArtifacts,
  });
  // For the first change, which copies the menus as the household has them.
  const config = useQuery({ queryKey: ["config"], queryFn: api.getConfig, enabled });
  const plugins = useQuery({
    queryKey: ["plugins"],
    queryFn: api.plugins,
    enabled,
    retry: false,
  });

  const artifacts: MenuArtifact[] = (list.data?.artifacts ?? []).map((a) => ({
    id: a.id,
    title: a.title,
    kind: a.kind,
  }));
  const arrangement: OwnArrangement | undefined = menu
    ? { menu, artifacts: artifacts.map((a) => a.id) }
    : undefined;

  const set = useMutation({
    mutationFn: api.setOwnMenu,
    onSuccess: (view) => queryClient.setQueryData(OWN_MENU, view),
  });
  const forget = useMutation({
    mutationFn: api.forgetOwnMenu,
    onSuccess: () => queryClient.setQueryData(OWN_MENU, { menu: null, kept: true }),
  });

  /** Theirs, or a copy of the household's to change. */
  const base = (): OwnMenu =>
    menu ??
    ownFrom(
      menuLayout(
        config.data?.effective,
        undefined,
        pluginPages(plugins.data ?? []).map((p) => p.id),
      ),
    );

  return {
    available: own.data?.kept === true,
    /** Still finding out: the menus wait rather than show the
        household's and then jump to theirs. */
    settling: own.isLoading || list.isLoading,
    ready: own.isSuccess && (!holdsArtifacts || list.isSuccess) && config.isSuccess,
    menu,
    arrangement,
    artifacts,
    busy: set.isPending || forget.isPending,
    error: set.error ?? forget.error,
    save: (next: OwnMenu) => set.mutate(next),
    forget: () => forget.mutate(),
    has: (id: number) =>
      Boolean(menu && [...menu.avatar, ...menu.main].includes(artifactEntry(id))),
    add: (id: number) => set.mutate(withArtifact(base(), id)),
    remove: (id: number) => menu && set.mutate(withoutArtifact(menu, id)),
  };
}
