import { useState } from "react";
import { MenuCard } from "@/components/MenuCard";
import type { Lists } from "@/components/MenuCard";
import { Button } from "@/components/ui/button";
import { useOwnMenu } from "@/hooks/useOwnMenu";
import { menuLayout } from "@/lib/menu";
import type { MediaShown, MenuEntry } from "@/lib/menu";
import { mediaShownOf } from "@/lib/menu";
import type { PluginPageEntry } from "@/lib/plugins";
import { cn } from "@/lib/utils";

/** Whose menu Settings → Menu arranges. */
export type MenuScope = "own" | "house";

export interface MenuSettingsProps {
  /** The effective config, for the household's `[menu]`. */
  effective: unknown;
  pages: PluginPageEntry[];
  /** While the household's menu is being saved. */
  saving: boolean;
  onHousehold: (next: Lists & { hidden: MenuEntry[] }) => void;
  onMediaShown: (shown: MediaShown) => void;
}

/**
 * Settings → Menu: your own menu, or everyone's.
 *
 * Your own is the one the menus show you; the first change you make
 * copies everyone's and keeps it as yours, and *Use everyone's menu*
 * lets it go. Everyone's is `[menu]`, which whoever has no menu of their
 * own follows. Without sign-in or a database there is only everyone's.
 */
export function MenuSettings({
  effective,
  pages,
  saving,
  onHousehold,
  onMediaShown,
}: MenuSettingsProps) {
  const own = useOwnMenu();
  const [scope, setScope] = useState<MenuScope>("own");
  const shown: MenuScope = own.available ? scope : "house";
  const pageIds = pages.map((p) => p.id);

  return (
    <div className="flex flex-col gap-3">
      {own.available && (
        <div className="flex flex-col gap-2">
          <div
            role="group"
            aria-label="Whose menu"
            className="bg-muted flex w-fit gap-1 rounded-lg p-1"
          >
            <ScopeButton current={shown} value="own" onPick={setScope}>
              Your menu
            </ScopeButton>
            <ScopeButton current={shown} value="house" onPick={setScope}>
              Everyone's menu
            </ScopeButton>
          </div>
          <p className="text-muted-foreground text-sm">
            {shown === "house"
              ? "The menus for everyone who hasn't arranged their own."
              : own.menu
                ? "Your own arrangement. Nobody else's menus change."
                : "You follow everyone's menu. A change here makes a menu of your own."}
          </p>
          {shown === "own" && own.menu && (
            <Button
              variant="outline"
              size="sm"
              className="w-fit"
              disabled={own.busy}
              onClick={own.forget}
            >
              Use everyone's menu
            </Button>
          )}
          {own.error && (
            <p role="alert" className="text-destructive text-sm">
              {own.error.message}
            </p>
          )}
        </div>
      )}
      {shown === "own" ? (
        <MenuCard
          layout={menuLayout(effective, undefined, pageIds, own.arrangement)}
          pages={pages}
          artifacts={own.artifacts}
          disabled={!own.ready || own.busy}
          onChange={({ avatar, main, hidden }) => own.save({ avatar, main, hidden })}
        />
      ) : (
        <MenuCard
          layout={menuLayout(effective, undefined, pageIds)}
          pages={pages}
          mediaShown={mediaShownOf(effective)}
          onMediaShown={onMediaShown}
          disabled={saving}
          onChange={onHousehold}
        />
      )}
    </div>
  );
}

function ScopeButton({
  current,
  value,
  onPick,
  children,
}: {
  current: MenuScope;
  value: MenuScope;
  onPick: (scope: MenuScope) => void;
  children: React.ReactNode;
}) {
  const active = current === value;
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={() => onPick(value)}
      className={cn(
        "rounded-md px-3 py-1.5 text-sm transition-colors",
        "focus-visible:ring-2 focus-visible:ring-ring/50 focus-visible:outline-none",
        active
          ? "bg-background text-foreground shadow-sm"
          : "text-muted-foreground hover:text-foreground",
      )}
    >
      {children}
    </button>
  );
}
