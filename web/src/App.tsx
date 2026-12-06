import { Suspense, lazy, useCallback, useEffect } from "react";
import { useQuery } from "@tanstack/react-query";
import { ChevronLeft } from "lucide-react";
import { AutomationsPage } from "@/components/AutomationsPage";
import { ChatPage } from "@/components/ChatPage";
import { ConfigPanel } from "@/components/ConfigPanel";
import { GroceriesPage } from "@/components/GroceriesPage";
import { MediaPage, somethingPlays } from "@/components/MediaPage";
import { AvatarMenu } from "@/components/AvatarMenu";
import { MyProfile } from "@/components/MyProfile";
import { NotificationBell } from "@/components/NotificationBell";
import { RestartingScreen } from "@/components/RestartingScreen";
import { NotificationsPage } from "@/components/NotificationsPage";
import { PluginPageView } from "@/components/PluginPageView";
import { RoomDashboard } from "@/components/RoomDashboard";
import { SignIn } from "@/components/SignIn";
import { SkillsPage } from "@/components/SkillsPage";
import { TabBar } from "@/components/TabBar";
import { Skeleton } from "@/components/ui/skeleton";
import { api } from "@/lib/api";
import { menuLayout } from "@/lib/menu";
import { useOwnMenu } from "@/hooks/useOwnMenu";
import { pageRoute, pluginPages } from "@/lib/plugins";
import { startWaiting } from "@/lib/restart";
import type { PluginPageEntry } from "@/lib/plugins";
import { useRoute } from "@/lib/route";
import { useTheme } from "@/lib/theme";
import { useRestartStatus } from "@/hooks/useRestartStatus";
import { useUpdateStatus } from "@/hooks/useUpdateStatus";
import { useReloadOnNewBuild } from "@/hooks/useReloadOnNewBuild";
import { settingsDotFor } from "@/lib/update";
import { cn } from "@/lib/utils";

// Its own chunk: React Flow and dagre are a quarter of the app,
// and only this one page draws with them.
const AutomationEditor = lazy(() =>
  import("@/components/AutomationEditor").then((m) => ({ default: m.AutomationEditor })),
);

function editor(id?: string) {
  return (
    <Suspense fallback={<Skeleton className="h-96 w-full" />}>
      <AutomationEditor id={id} />
    </Suspense>
  );
}

interface Screen {
  /** The route this screen is, which an unknown one is not. */
  at: string;
  title: string;
  /** The page sizes its own bottom: the chat pins its composer there,
      and the page's padding under it would only be a gap. */
  ownsBottom?: boolean;
  /** Where the back button goes, for a page inside a tab. */
  parent?: string;
  body: React.ReactNode;
}

/**
 * The house, and the few other places the tab bar leads.
 */
export function App() {
  const route = useRoute();
  // Held here, not on the Me page that shows the switch: following the
  // system theme as it changes has to keep happening on every page.
  const [theme, setTheme] = useTheme();
  // Not refetched on focus like everything else: signing out in another
  // tab should not yank this one to a sign-in screen mid-press. The
  // 401s would say so anyway, and on the next load.
  const auth = useQuery({
    queryKey: ["auth"],
    queryFn: api.authStatus,
    refetchOnWindowFocus: false,
    staleTime: Infinity,
  });
  const refused = Boolean(auth.data?.enabled && !auth.data.signed_in_as);
  // The menu's arrangement lives in the config, which the dashboard
  // asks for anyway: one query, shared through its key.
  const config = useQuery({
    queryKey: ["config"],
    queryFn: api.getConfig,
    enabled: !auth.isLoading && !refused,
  });
  // What plays, for whether the Media entry is in the menu. The same
  // queries the dashboard and the Media page use, so one fetch serves.
  const music = useQuery({
    queryKey: ["music"],
    queryFn: api.music,
    enabled: !auth.isLoading && !refused,
    retry: false,
    refetchInterval: 15_000,
  });
  const tv = useQuery({
    queryKey: ["tv"],
    queryFn: api.tv,
    enabled: !auth.isLoading && !refused,
    retry: false,
    refetchInterval: 60_000,
  });
  // The plugins' pages join the menu. A 501 is a Niles that runs no
  // plugins, which is a fine answer and not worth asking again.
  const plugins = useQuery({
    queryKey: ["plugins"],
    queryFn: api.plugins,
    enabled: !auth.isLoading && !refused,
    retry: false,
  });
  // Their own menu, in place of the household's, once signed in.
  const own = useOwnMenu(Boolean(auth.data?.signed_in_as));
  const restart = useRestartStatus(!auth.isLoading && !refused);
  const update = useUpdateStatus(!auth.isLoading && !refused);
  // A page's script is the build that served it: when another one
  // answers, load its own, once. A Niles from before builds were named
  // answers without one (a rollback under an open page); that is no
  // answer here, not a crash.
  useReloadOnNewBuild(restart.data?.build?.commit);
  const settingsDot = settingsDotFor(restart.data, update.data);

  const pages = pluginPages(plugins.data ?? []);
  const screen = screenFor(route, pages);

  // A new page starts at its top. `#root` is what scrolls, not the
  // document — see globals.css. A page that owns its bottom scrolls
  // itself: the chat opens at its newest message, and this effect runs
  // after the chat's own, so it would undo that.
  const ownsBottom = Boolean(screen.ownsBottom);
  useEffect(() => {
    if (!ownsBottom) document.getElementById("root")?.scrollTo(0, 0);
  }, [route, ownsBottom]);

  // A page loaded while Niles was already on its way down waits with
  // the rest.
  useEffect(() => {
    if (restart.data?.restarting) {
      startWaiting({
        before: restart.data.boot.id,
        supervisor: restart.data.supervisor,
      });
    }
  }, [restart.data]);

  // The header's height, for what sticks under it as a page scrolls
  // (the chat's Niles, see ChatView). Measured: the header wraps and
  // grows with what its menu holds.
  const header = useCallback((el: HTMLElement | null) => {
    if (!el || typeof ResizeObserver === "undefined") return;
    const root = document.documentElement;
    const observer = new ResizeObserver(() =>
      root.style.setProperty("--header-h", `${el.offsetHeight}px`),
    );
    observer.observe(el);
    return () => {
      observer.disconnect();
      root.style.removeProperty("--header-h");
    };
  }, []);

  // Nothing is worth drawing before we know whether it will be refused.
  if (auth.isLoading) {
    return (
      <main className="mx-auto flex w-full max-w-5xl flex-col gap-4 px-4 py-6">
        <Skeleton className="h-8 w-40" />
        <Skeleton className="h-64 w-full" />
      </main>
    );
  }

  // A refused sign-in comes back on the URL rather than in a body,
  // because the browser followed a redirect to get here.
  const refusal = new URLSearchParams(window.location.search).get("sign_in_error");
  if (refused) {
    return <SignIn error={refusal ?? undefined} />;
  }

  const email = auth.data?.signed_in_as ?? undefined;
  const avatarUrl = auth.data?.avatar_url ?? undefined;
  const layout =
    config.isPending || own.settling
      ? undefined
      : menuLayout(
          config.data?.effective,
          somethingPlays(music.data, tv.data?.status?.on),
          pages.map((p) => p.id),
          own.arrangement,
        );

  return (
    // The bottom padding on a phone is the tab bar's height, so the last
    // card can scroll clear of it.
    <main
      className={cn(
        "mx-auto flex w-full max-w-5xl flex-col gap-2 px-4 pt-[calc(env(safe-area-inset-top)+0.25rem)] sm:gap-4 sm:px-6 sm:pt-[calc(env(safe-area-inset-top)+1.5rem)]",
        !screen.ownsBottom &&
          "pb-[calc(env(safe-area-inset-bottom)+3.5rem)] sm:pb-[calc(env(safe-area-inset-bottom)+1.5rem)]",
      )}
    >
      {/* What would sit under the status bar on a phone, covered, so a
          page scrolling up goes behind it rather than under the clock.
          Nothing on a desk, which has no inset. */}
      <div
        aria-hidden
        className="bg-background pointer-events-none fixed inset-x-0 top-0 z-40 h-[env(safe-area-inset-top)]"
      />
      {/* Stays at the top as a long page scrolls, in a hand as on a desk:
          the bell and the avatar are there, and the chat's conversation
          can be pages long. The negative margins undo the padding that
          gives it its own background edge to edge, so unscrolled it sits
          where it did; on a phone that padding includes the status bar. */}
      <header
        ref={header}
        className="bg-background sticky top-0 z-30 -mx-4 -mt-[calc(env(safe-area-inset-top)+0.25rem)] -mb-2 flex items-center gap-2 px-4 pt-[calc(env(safe-area-inset-top)+0.25rem)] pb-2 sm:-mx-6 sm:-mt-6 sm:px-6 sm:pt-6"
      >
        {screen.parent && (
          <a
            href={screen.parent}
            aria-label="Back"
            className={cn(
              "text-muted-foreground hover:text-foreground -ml-2 flex size-9 shrink-0 items-center justify-center rounded-full transition-colors",
              "focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none",
            )}
          >
            <ChevronLeft className="size-5" />
          </a>
        )}
        {/* Large and plain, the way a phone app titles a screen: it
            says where you are rather than offering somewhere to go.

            The name is the exception, and is set as the wordmark — the
            same face, weight and tracking as the sign-in screen, at the
            size a header bar can carry. "Settings" is a screen title,
            not the name, so it stays in the heading face: a serif there
            would be the brand claiming to be a destination. */}
        {screen.at === "/" ? (
          <h1 className="font-wordmark flex-1 truncate text-2xl font-medium tracking-wide">
            Niles
          </h1>
        ) : (
          <h1 className="font-heading flex-1 truncate text-2xl font-semibold tracking-tight">
            {screen.title}
          </h1>
        )}
        {/* Nothing after Home until the arrangement is known: an entry
            somebody hid should not flash up on every load. */}
        <TabBar
          route={screen.at}
          menu={layout?.main ?? []}
          pages={pages}
          artifacts={own.artifacts}
          settingsDot={settingsDot}
        />
        {/* Notifications are someone's own, so only with someone signed in. */}
        {email && <NotificationBell current={screen.at === "/notifications"} />}
        <AvatarMenu
          email={email}
          avatarUrl={avatarUrl}
          items={layout?.avatar ?? []}
          pages={pages}
          artifacts={own.artifacts}
          theme={theme}
          onTheme={setTheme}
          settingsDot={settingsDot}
        />
      </header>

      {screen.body}
      <RestartingScreen />
    </main>
  );
}

function screenFor(route: string, pages: PluginPageEntry[]): Screen {
  switch (route) {
    case "/groceries":
      return { at: route, title: "Groceries", body: <GroceriesPage /> };
    case "/media":
      return { at: route, title: "Media", body: <MediaPage /> };
    case "/chat":
      return { at: route, title: "Chat", ownsBottom: true, body: <ChatPage /> };
    // "#/me" was the Me page before the avatar menu took its place; an
    // old bookmark to it lands on the profile.
    case "/me":
    case "/me/profile":
      return { at: "/me/profile", title: "My profile", body: <MyProfile /> };
    case "/me/settings":
      return { at: route, title: "Settings", body: <ConfigPanel /> };
    case "/automations":
      return { at: route, title: "Automations", body: <AutomationsPage /> };
    case "/automations/new":
      return {
        at: route,
        title: "New automation",
        parent: "#/automations",
        body: editor(),
      };
    case "/skills":
      return { at: route, title: "Skills", body: <SkillsPage /> };
    case "/notifications":
      return { at: route, title: "Notifications", body: <NotificationsPage /> };
  }
  // A section of My profile, by its id: `#/me/profile/strava`.
  if (route.startsWith("/me/profile/")) {
    return { at: route, title: "My profile", body: <MyProfile /> };
  }
  // A section of Settings, by its id: `#/me/settings/voice`.
  if (route.startsWith("/me/settings/")) {
    return { at: route, title: "Settings", body: <ConfigPanel /> };
  }
  const rule = /^\/automations\/([^/]+)$/.exec(route);
  if (rule) {
    return {
      at: route,
      title: "Automation",
      parent: "#/automations",
      body: editor(decodeURIComponent(rule[1])),
    };
  }
  // A plugin's page, by its route even before the plugins are listed,
  // so a refresh lands on it rather than on the house.
  const page = pageRoute(route);
  if (page) {
    const entry = pages.find((p) => p.plugin === page.plugin && p.page === page.page);
    return {
      at: route,
      title: entry?.label ?? "",
      body: <PluginPageView plugin={page.plugin} page={page.page} />,
    };
  }
  // Anything unknown is the house: an old bookmark or a mistyped hash
  // should land somewhere useful rather than on a blank page.
  return { at: "/", title: "Niles", body: <RoomDashboard /> };
}
