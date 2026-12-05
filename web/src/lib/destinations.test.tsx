import { describe, expect, it } from "vitest";
import { destinationOf } from "./destinations";

describe("destinationOf", () => {
  const ARTIFACTS = [{ id: 12, title: "Thailand trip", kind: "trip" }];

  it("leads an artifact on the menu to it in the chat, under its title", () => {
    const destination = destinationOf("artifact:12", [], ARTIFACTS);
    expect(destination?.label).toBe("Thailand trip");
    expect(destination?.href).toBe("#/chat?artifact=12");
  });

  it("leaves out an artifact they cannot open", () => {
    expect(destinationOf("artifact:13", [], ARTIFACTS)).toBeUndefined();
  });
});
