import { useLayoutEffect, useRef, type RefObject } from "react";

/** Where a part sat, relative to the box, at the last commit. */
type Spot = { left: number; top: number };

const PARTS = "[data-slot=input-group-control], button";
const EASE = "cubic-bezier(0.32, 0.72, 0, 1)";
const DURATION = 220;

function spots(box: HTMLElement): Map<Element, Spot> {
  const origin = box.getBoundingClientRect();
  const found = new Map<Element, Spot>();
  for (const part of Array.from(box.querySelectorAll(PARTS))) {
    const r = part.getBoundingClientRect();
    found.set(part, { left: r.left - origin.left, top: r.top - origin.top });
  }
  return found;
}

/**
 * Glides a box between two layouts when `layout` changes, instead of
 * letting it jump.
 *
 * The layouts differ only in classes, so the browser can't transition
 * them itself. This is FLIP: after each commit it notes the box's height
 * and where its field and buttons sit; when `layout` flips, it starts
 * each of them from the old place and animates them into the new one.
 * Positions are kept relative to the box, so scrolling or the keyboard
 * moving the whole box doesn't count as a change.
 *
 * Only where `media` matches, and never with reduced motion.
 */
export function useMorph(box: RefObject<HTMLElement | null>, layout: string, media: string) {
  const last = useRef<{ layout: string; height: number; spots: Map<Element, Spot> } | null>(null);

  useLayoutEffect(() => {
    const el = box.current;
    if (!el) return;
    const before = last.current;
    const now = { layout, height: el.getBoundingClientRect().height, spots: spots(el) };
    last.current = now;
    if (!before || before.layout === layout || typeof el.animate !== "function") return;
    if (!window.matchMedia?.(media).matches) return;
    if (window.matchMedia?.("(prefers-reduced-motion: reduce)").matches) return;

    const timing = { duration: DURATION, easing: EASE };
    // Held at a height it doesn't fit, a flex box squeezes its children
    // out of the places just measured; they keep their size and the box
    // clips them instead.
    const children = Array.from(el.children) as HTMLElement[];
    for (const child of children) child.style.flex = "none";
    el.animate(
      [
        { height: `${before.height}px`, overflow: "clip" },
        { height: `${now.height}px`, overflow: "clip" },
      ],
      timing,
    ).finished.then(
      () => children.forEach((child) => child.style.removeProperty("flex")),
      () => children.forEach((child) => child.style.removeProperty("flex")),
    );
    for (const [part, to] of now.spots) {
      const from = before.spots.get(part);
      if (!from) continue;
      const dx = from.left - to.left;
      const dy = from.top - to.top;
      if (!dx && !dy) continue;
      (part as HTMLElement).animate(
        [{ transform: `translate(${dx}px, ${dy}px)` }, { transform: "none" }],
        timing,
      );
    }
  });
}
