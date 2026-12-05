import { DESTINATIONS, HOME, destinationOf } from "@/lib/destinations";
import type { Destination, MenuArtifact } from "@/lib/destinations";
import { AVATAR_UNLESS_PLACED, MOVABLE } from "@/lib/menu";
import type { MenuItem } from "@/lib/menu";
import type { PluginPageEntry } from "@/lib/plugins";
import { cn } from "@/lib/utils";

export interface TabBarProps {
  /** The current route, from `useRoute`. */
  route: string;
  /** The main navigation after Home, from `menuLayout`. */
  menu?: MenuItem[];
  /** The plugins' pages, for the entries that are theirs. */
  pages?: PluginPageEntry[];
  /** The artifacts on the person's own menu. */
  artifacts?: MenuArtifact[];
  /** Why the Settings entry carries a dot, for a screen reader: a
      restart is waiting, an update is available. */
  settingsDot?: string;
}

const UNARRANGED: MenuItem[] = MOVABLE.filter(
  (id) => id !== "settings" && !AVATAR_UNLESS_PLACED.includes(id),
).map((id) => ({
  id,
  hidden: false,
}));

/**
 * The main navigation, at the bottom of a phone where a thumb is.
 *
 * From `sm` the same links sit in the header instead: at the bottom of a
 * desktop window they would be a long way from everything else. Home
 * comes first; the rest is what Settings → Menu put here. You — your
 * profile, the look of the app — are in the avatar menu in the corner.
 */
export function TabBar({
  route,
  menu = UNARRANGED,
  pages = [],
  artifacts = [],
  settingsDot,
}: TabBarProps) {
  const tabs: Destination[] = [
    HOME,
    ...menu
      .filter((item) => !item.hidden)
      .flatMap((item) => destinationOf(item.id, pages, artifacts) ?? []),
  ];

  return (
    <nav
      aria-label="Main"
      className={cn(
        "border-border bg-background/90 fixed inset-x-0 bottom-0 z-40 border-t backdrop-blur",
        "pb-[env(safe-area-inset-bottom)]",
        "sm:static sm:z-auto sm:border-0 sm:bg-transparent sm:pb-0 sm:backdrop-blur-none",
        // Out of the way while somebody types in the chat: on a phone
        // the keyboard already takes half the screen.
        "max-sm:in-data-typing:hidden",
      )}
    >
      <ul className="mx-auto flex max-w-md sm:max-w-none sm:gap-1">
        {tabs.map((tab) => {
          const active = tab.owns(route);
          const dotted = Boolean(settingsDot) && tab.href === DESTINATIONS.settings.href;
          return (
            <li key={tab.href} className="flex-1 sm:flex-none">
              <a
                href={tab.href}
                aria-current={active ? "page" : undefined}
                aria-label={dotted ? `${tab.label}, ${settingsDot}` : undefined}
                className={cn(
                  // Held 8px off the bar's top edge rather than centred:
                  // centred, the icons sat right against it. The bar keeps
                  // its height; the chat and the page padding count on it.
                  "flex h-12 flex-col items-center justify-start gap-0.5 pt-2 text-[11px] font-medium transition-colors",
                  "sm:h-9 sm:flex-row sm:justify-center sm:gap-2 sm:rounded-full sm:px-3 sm:pt-0 sm:text-sm",
                  "focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none",
                  "[&_svg]:size-6 sm:[&_svg]:size-4",
                  dotted && "relative",
                  active
                    ? "text-foreground sm:bg-muted"
                    : "text-muted-foreground hover:text-foreground",
                )}
              >
                {tab.icon}
                {tab.label}
                {dotted && (
                  <span
                    aria-hidden
                    className="bg-primary absolute top-1.5 right-1/4 size-2 rounded-full sm:top-1 sm:right-1"
                  />
                )}
              </a>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
