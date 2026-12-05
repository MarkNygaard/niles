import { useEffect, useRef, useState } from "react";
import { Ellipsis, Mic, Pencil, Pin, PinOff, SquarePen, Trash2 } from "lucide-react";
import { Button } from "@/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu";
import { Input } from "@/components/ui/input";
import { Skeleton } from "@/components/ui/skeleton";
import type { ConversationSummary } from "@/lib/api";
import { relativeTime } from "@/lib/skills";
import { cn } from "@/lib/utils";

export interface ConversationListProps {
  /** Undefined while they are on their way. */
  conversations?: ConversationSummary[];
  error?: string;
  /** The one on screen, if it is in the list. */
  current?: number | null;
  onPick: (id: number) => void;
  onNew: () => void;
  onDelete: (id: number) => Promise<unknown>;
  /** Pin it to the top of the list (`true`) or let it go back (`false`). */
  onPin: (id: number, pinned: boolean) => Promise<unknown>;
  /** Name it. An empty title gives back the automatic one. */
  onRename: (id: number, title: string) => Promise<unknown>;
}

/** The longest name the server takes. */
export const TITLE_CHARS = 60;

/**
 * The person's past conversations with Niles, spoken and typed: the
 * Conversations tab of Niles's panel. Pinned ones sit on top under their
 * own heading, the rest follow newest first, in the order the server sends.
 */
export function ConversationList({
  conversations,
  error,
  current,
  onPick,
  onNew,
  onDelete,
  onPin,
  onRename,
}: ConversationListProps) {
  const [confirming, setConfirming] = useState<ConversationSummary>();
  const [renaming, setRenaming] = useState<number>();
  // Rename was picked from a row's menu: the menu closing must not put
  // the focus back on its button, or the field would lose it at once.
  const renamePicked = useRef(false);
  const [deleting, setDeleting] = useState(false);
  const [deleteError, setDeleteError] = useState<string>();

  const leaveConfirm = () => {
    setConfirming(undefined);
    setDeleteError(undefined);
  };

  const remove = async (id: number) => {
    setDeleting(true);
    setDeleteError(undefined);
    try {
      await onDelete(id);
      setConfirming(undefined);
    } catch (e) {
      setDeleteError(e instanceof Error ? e.message : String(e));
    } finally {
      setDeleting(false);
    }
  };

  // In place of the list rather than over it: a dialog on top of the
  // panel would be a third layer for a yes or no.
  if (confirming) {
    return (
      <div className="flex flex-col gap-3 px-2 py-1">
        <div>
          <h4 className="font-heading text-base leading-snug font-medium">
            Delete this conversation?
          </h4>
          <p className="text-muted-foreground text-sm break-words">{confirming.title}</p>
        </div>
        {deleteError && <p className="text-destructive text-sm">{deleteError}</p>}
        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={leaveConfirm}>
            Keep it
          </Button>
          <Button variant="destructive" disabled={deleting} onClick={() => remove(confirming.id)}>
            Delete
          </Button>
        </div>
      </div>
    );
  }

  const row = cn(
    "min-w-0 flex-1 rounded-lg px-2 py-2 text-left transition-colors",
    "hover:bg-muted focus-visible:ring-3 focus-visible:ring-ring/50 focus-visible:outline-none",
  );

  const pinned = conversations?.filter((c) => c.pinned_at) ?? [];
  const recent = conversations?.filter((c) => !c.pinned_at) ?? [];

  const item = (c: ConversationSummary) => (
    <li key={c.id} className="flex min-h-13 items-center gap-1">
      {renaming === c.id ? (
        <TitleField
          title={c.title}
          onDone={(title) => {
            setRenaming(undefined);
            if (title !== undefined && title !== c.title) {
              void onRename(c.id, title).catch(() => undefined);
            }
          }}
        />
      ) : (
        <button
          type="button"
          aria-current={c.id === current ? "true" : undefined}
          onClick={() => onPick(c.id)}
          className={cn(row, c.id === current && "bg-muted")}
        >
          <span className="block truncate text-sm">{c.title}</span>
          <span className="text-muted-foreground flex items-center gap-1 text-xs">
            {c.spoken && (
              <span role="img" aria-label="Said to a satellite" className="inline-flex">
                <Mic className="size-3" aria-hidden />
              </span>
            )}
            {relativeTime(c.last_at)} · {c.turns === 1 ? "1 turn" : `${c.turns} turns`}
          </span>
        </button>
      )}
      <Button
        variant="ghost"
        size="icon"
        aria-label={c.pinned_at ? "Unpin" : "Pin"}
        onClick={() => void onPin(c.id, !c.pinned_at).catch(() => undefined)}
        className="text-muted-foreground shrink-0"
      >
        {c.pinned_at ? <PinOff /> : <Pin />}
      </Button>
      <DropdownMenu>
        <DropdownMenuTrigger
          render={<Button variant="ghost" size="icon" className="text-muted-foreground shrink-0" />}
          aria-label="More"
        >
          <Ellipsis />
        </DropdownMenuTrigger>
        <DropdownMenuContent
          align="end"
          className="w-36"
          finalFocus={() => {
            const picked = renamePicked.current;
            renamePicked.current = false;
            return !picked;
          }}
        >
          <DropdownMenuItem
            onClick={() => {
              renamePicked.current = true;
              setRenaming(c.id);
            }}
          >
            <Pencil />
            Rename
          </DropdownMenuItem>
          <DropdownMenuItem variant="destructive" onClick={() => setConfirming(c)}>
            <Trash2 />
            Delete
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </li>
  );

  return (
    <div className="flex flex-col gap-1">
      <button type="button" onClick={onNew} className={cn(row, "flex items-center gap-2 text-sm")}>
        <SquarePen aria-hidden className="text-muted-foreground size-4" />
        New chat
      </button>
      {error ? (
        <p className="text-destructive px-2 py-1 text-sm">{error}</p>
      ) : conversations === undefined ? (
        <div className="flex flex-col gap-2 p-2">
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-10 w-full" />
        </div>
      ) : conversations.length === 0 ? (
        <p className="text-muted-foreground px-2 py-1 text-sm">
          Nothing yet. What you say to Niles, out loud or here, is kept here.
        </p>
      ) : (
        <>
          {pinned.length > 0 && (
            <>
              <Heading>Pinned</Heading>
              <ul aria-label="Pinned conversations" className="flex flex-col">
                {pinned.map(item)}
              </ul>
              {recent.length > 0 && <Heading>Recent</Heading>}
            </>
          )}
          {recent.length > 0 && (
            <ul aria-label="Conversations" className="flex flex-col">
              {recent.map(item)}
            </ul>
          )}
        </>
      )}
    </div>
  );
}

/**
 * A row's title as a field, focused with the text selected. Enter or
 * leaving it saves; Escape gives up. `onDone` gets the trimmed title, or
 * undefined when nothing is to be saved.
 */
function TitleField({
  title,
  onDone,
}: {
  title: string;
  onDone: (title: string | undefined) => void;
}) {
  const input = useRef<HTMLInputElement>(null);
  // Enter or Escape has answered: the blur that follows must not again.
  const done = useRef(false);
  const finish = (title: string | undefined) => {
    if (done.current) return;
    done.current = true;
    onDone(title);
  };

  useEffect(() => {
    input.current?.focus();
    input.current?.select();
  }, []);

  return (
    <Input
      ref={input}
      aria-label="Conversation name"
      defaultValue={title}
      maxLength={TITLE_CHARS}
      className="mx-1 h-9 min-w-0 flex-1"
      onKeyDown={(e) => {
        if (e.key === "Enter") {
          e.preventDefault();
          finish(e.currentTarget.value.trim());
        } else if (e.key === "Escape") {
          e.preventDefault();
          e.stopPropagation();
          finish(undefined);
        }
      }}
      onBlur={(e) => finish(e.currentTarget.value.trim())}
    />
  );
}

function Heading({ children }: { children: string }) {
  return <h4 className="text-muted-foreground px-2 pt-2 text-xs font-medium">{children}</h4>;
}
