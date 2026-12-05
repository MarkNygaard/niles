import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { ClimatePanel, summarise } from "@/components/ClimatePanel";
import { fractionOf, settingAt } from "@/components/ThermostatDial";
import type { Zone } from "@/lib/api";

function zone(overrides: Partial<Zone> = {}): Zone {
  return {
    id: 6,
    name: "Living Room",
    room: "living_room",
    temperature: 23.9,
    humidity: 60,
    target: null,
    on: false,
    overridden: true,
    reachable: true,
    until: null,
    heating: false,
    heating_power: null,
    placed_by: "name",
    ...overrides,
  };
}

function setup(z: Zone) {
  const onHeat = vi.fn();
  const onOff = vi.fn();
  const onResume = vi.fn();
  render(
    <ClimatePanel
      zone={z}
      onHeat={onHeat}
      onOff={onOff}
      onResume={onResume}
    />,
  );
  return { onHeat, onOff, onResume };
}

// The dial is dragged, which jsdom has no geometry for — so the two
// conversions it is built on are tested directly.
describe("the dial's range", () => {
  it("keeps off at the bottom and the warmest at the top", () => {
    expect(fractionOf(25)).toBe(1);
    expect(fractionOf(null)).toBeLessThan(0.2);
  });

  it("draws off where the coldest setting is, not on an empty column", () => {
    // An empty column reads as broken rather than as off: the rounded
    // cap and the grip have to be somewhere.
    expect(fractionOf(null)).toBe(fractionOf(5));
    expect(fractionOf(null)).toBeGreaterThan(0);
  });

  it("still treats the bottom of the travel as off rather than as 5°", () => {
    // Drawn the same, meant differently — which is what the sheet
    // colour and the reading are for.
    expect(settingAt(0)).toBeNull();
    expect(settingAt(fractionOf(5))).toBe(5);
  });

  it("clamps rather than running past tado's range", () => {
    expect(settingAt(2)).toBe(25);
  });

  it("lands on half degrees", () => {
    // The resolution tado takes. A thermostat you can set to 20.37°
    // is one that rounds your answer without telling you.
    for (const fraction of [0.3, 0.45, 0.6, 0.77, 0.9]) {
      const setting = settingAt(fraction)!;
      expect(setting * 2).toBe(Math.round(setting * 2));
    }
  });

  it("reaches every temperature between the two ends", () => {
    expect(settingAt(OFF_EDGE)).toBe(5);
    expect(settingAt(1)).toBe(25);
  });
});

/** Just inside the temperature part of the column. */
const OFF_EDGE = fractionOf(5);

describe("summarise", () => {
  it("names the override that nothing will end", () => {
    // The one worth pointing at: it lasts until somebody remembers it.
    expect(summarise(zone({ overridden: true, until: null }))).toBe(
      "Set by hand, until you resume the schedule",
    );
  });

  it("says when a timed override ends", () => {
    expect(
      summarise(zone({ overridden: true, until: "2026-09-15T18:30:00Z" })),
    ).toMatch(/^Set by hand, until \d/);
  });

  it("says when nobody has interfered", () => {
    expect(summarise(zone({ overridden: false }))).toBe(
      "Following the schedule",
    );
  });
});

describe("ClimatePanel", () => {
  it("says off, and what tado means by it", () => {
    // A zone that is off is not doing nothing — it still heats below
    // about 5° so the pipes survive.
    setup(zone({ on: false }));
    expect(screen.getByText("Off")).toBeInTheDocument();
    expect(screen.getByText("Frost protection")).toBeInTheDocument();
  });

  it("keeps the dial when the zone is off", () => {
    // Turning the heating off and turning it down are the same motion.
    // Swapping the control for a block of text at the end of that
    // motion would break the gesture halfway through.
    setup(zone({ on: false }));
    const dial = screen.getByRole("slider", { name: "Target temperature" });
    expect(dial).toHaveAttribute("aria-valuetext", "Off");
  });

  it("shows the dial at the temperature it is holding", () => {
    setup(zone({ on: true, target: 21 }));
    expect(
      screen.getByRole("slider", { name: "Target temperature" }),
    ).toHaveAttribute("aria-valuenow", "21");
  });

  /**
   * Drive a real drag.
   *
   * jsdom has no layout, so the column has to be told how tall it is,
   * and no pointer capture, so that has to be stubbed. Worth the
   * trouble: the snap-back only happens when `dragging` goes false,
   * which the keyboard path never does — a keyboard-only test passes
   * against the bug.
   */
  function drag(dial: HTMLElement, toY: number) {
    dial.getBoundingClientRect = () =>
      ({ top: 0, bottom: 200, height: 200, left: 0, right: 100, width: 100 }) as DOMRect;
    dial.setPointerCapture = () => {};
    fireEvent.pointerDown(dial, { clientY: 180, pointerId: 1 });
    fireEvent.pointerMove(dial, { clientY: toY, pointerId: 1 });
    fireEvent.pointerUp(dial, { clientY: toY, pointerId: 1 });
  }

  it("goes on showing what was asked for until the zone agrees", () => {
    // Letting go used to snap the dial back to the old target, because
    // tado has only just been told and the page does not ask again for
    // a second or so. It jumped back, then forward — twice, for one
    // drag.
    const props = { onHeat: vi.fn(), onOff: vi.fn(), onResume: vi.fn() };
    const { rerender } = render(
      <ClimatePanel zone={zone({ on: true, target: 20 })} {...props} />,
    );
    const dial = screen.getByRole("slider", { name: "Target temperature" });
    // Halfway up the column, which is a good deal warmer than 20.
    drag(dial, 100);
    const asked = dial.getAttribute("aria-valuenow");
    expect(asked).not.toBe("20");

    // The zone still reports the old value, as it will for a second.
    rerender(<ClimatePanel zone={zone({ on: true, target: 20 })} {...props} />);
    expect(dial).toHaveAttribute("aria-valuenow", asked!);
  });

  it("takes the zone's word once it catches up", () => {
    const props = { onHeat: vi.fn(), onOff: vi.fn(), onResume: vi.fn() };
    const { rerender } = render(
      <ClimatePanel zone={zone({ on: true, target: 20 })} {...props} />,
    );
    const dial = screen.getByRole("slider", { name: "Target temperature" });
    drag(dial, 100);
    const asked = Number(dial.getAttribute("aria-valuenow"));

    rerender(<ClimatePanel zone={zone({ on: true, target: asked })} {...props} />);
    expect(dial).toHaveAttribute("aria-valuenow", String(asked));

    // And a change from somewhere else lands afterwards, rather than
    // being held off by a request that is long since finished.
    rerender(<ClimatePanel zone={zone({ on: true, target: 18 })} {...props} />);
    expect(dial).toHaveAttribute("aria-valuenow", "18");
  });

  it("turns the zone off by taking the dial to the bottom", () => {
    const { onOff } = setup(zone({ on: true, target: 5 }));
    fireEvent.keyDown(
      screen.getByRole("slider", { name: "Target temperature" }),
      { key: "ArrowDown" },
    );
    expect(onOff).toHaveBeenCalled();
  });

  it("hands the zone back to the schedule", () => {
    const { onResume } = setup(zone({ overridden: true }));
    fireEvent.click(screen.getByRole("button", { name: /Resume schedule/ }));
    expect(onResume).toHaveBeenCalled();
  });

  it("offers nothing to resume when nothing is overridden", () => {
    setup(zone({ overridden: false }));
    expect(screen.queryByRole("button", { name: /Resume schedule/ })).toBeNull();
  });

  it("refuses to show a reading it cannot vouch for", () => {
    // tado keeps sending the last temperature it heard from an offline
    // valve. Showing it beside a live one is the lie this avoids.
    setup(zone({ reachable: false, temperature: null, humidity: null }));
    expect(screen.getByText("Not answering")).toBeInTheDocument();
    expect(screen.queryByRole("slider")).toBeNull();
  });
});

describe("the valve readout", () => {
  it("says how far open the valve is while the heating is on", () => {
    setup(zone({ on: true, target: 21, heating_power: 6.4 }));
    expect(screen.getByText("Valve")).toBeInTheDocument();
    expect(screen.getByText("6%")).toBeInTheDocument();
  });

  it("says nothing about the valve when the heating is off", () => {
    setup(zone({ on: false, heating_power: 0 }));
    expect(screen.queryByText("Valve")).not.toBeInTheDocument();
  });
});
