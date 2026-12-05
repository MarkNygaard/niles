import { useRef } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { render } from "@testing-library/react";
import { useMorph } from "@/hooks/useMorph";

function Box({ layout }: { layout: string }) {
  const box = useRef<HTMLDivElement>(null);
  useMorph(box, layout, "(max-width: 639.98px)");
  return (
    <div ref={box} data-testid="box">
      <button type="button">Attach</button>
    </div>
  );
}

/** Answers `matches` for the given queries, false for any other. */
function media(matching: string[]) {
  vi.stubGlobal("matchMedia", (query: string) => ({
    matches: matching.includes(query),
    media: query,
    addEventListener: () => {},
    removeEventListener: () => {},
  }));
}

/** A stand-in for jsdom's missing Element.animate. */
function stubAnimate() {
  const animate = vi.fn(() => ({ finished: Promise.resolve() }) as unknown as Animation);
  HTMLElement.prototype.animate = animate;
  return animate;
}

function flip() {
  const animate = stubAnimate();
  const { rerender } = render(<Box layout="row" />);
  rerender(<Box layout="rows" />);
  return animate;
}

describe("useMorph", () => {
  afterEach(() => {
    vi.unstubAllGlobals();
    // @ts-expect-error jsdom has none of its own to restore.
    delete HTMLElement.prototype.animate;
  });

  it("animates the box when the layout changes on a phone", () => {
    media(["(max-width: 639.98px)"]);
    expect(flip()).toHaveBeenCalled();
  });

  it("leaves a computer's box alone", () => {
    media([]);
    expect(flip()).not.toHaveBeenCalled();
  });

  it("does not move for somebody who asked for less motion", () => {
    media(["(max-width: 639.98px)", "(prefers-reduced-motion: reduce)"]);
    expect(flip()).not.toHaveBeenCalled();
  });

  it("does nothing when a render keeps the layout", () => {
    media(["(max-width: 639.98px)"]);
    const animate = stubAnimate();
    const { rerender } = render(<Box layout="row" />);
    rerender(<Box layout="row" />);
    expect(animate).not.toHaveBeenCalled();
  });
});
