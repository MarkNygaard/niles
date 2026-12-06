import { afterEach, describe, expect, it, vi } from "vitest";
import { act, render } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { App } from "@/App";
import { ChatView } from "@/components/ChatView";
import type { Turn } from "@/lib/api";

// Every other call stays pending: what is on the page around the chat
// doesn't matter here, only where `#root` is scrolled to.
vi.mock("@/lib/api", async (original) => {
  const real = await original<typeof import("@/lib/api")>();
  const api = new Proxy(
    {},
    {
      get: (_, name) =>
        name === "authStatus"
          ? () => Promise.resolve({ enabled: false })
          : () => new Promise(() => {}),
    },
  );
  return { ...real, api };
});

// A conversation that is already loaded, as it is when coming back to
// the chat: its turns are there on the first render.
vi.mock("@/components/ChatPage", () => ({
  ChatPage: () => (
    <ChatView
      turns={[1, 2, 3].map(
        (n): Turn => ({
          at: new Date().toISOString(),
          said: `question ${n}`,
          reply: `answer ${n}`,
          via: "app",
          room: null,
          by: null,
          proposal: null,
        }),
      )}
      onSend={() => {}}
      onNew={() => {}}
      onOpenPanel={() => {}}
      onAnswer={() => {}}
    />
  ),
}));

vi.mock("@/components/GroceriesPage", () => ({ GroceriesPage: () => <p>Groceries</p> }));

describe("where a page opens", () => {
  afterEach(() => {
    document.getElementById("root")?.remove();
    window.location.hash = "";
  });

  async function show(hash: string) {
    window.location.hash = hash;
    const root = document.body.appendChild(
      Object.assign(document.createElement("div"), { id: "root" }),
    );
    Object.defineProperty(root, "scrollHeight", { configurable: true, value: 3000 });
    root.scrollTo = vi.fn();
    const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
    render(
      <QueryClientProvider client={client}>
        <App />
      </QueryClientProvider>,
      { container: root },
    );
    // Past the sign-in check.
    await act(async () => {});
    return root;
  }

  async function go(hash: string) {
    await act(async () => {
      window.location.hash = hash;
      window.dispatchEvent(new HashChangeEvent("hashchange"));
    });
  }

  it("opens the chat at its newest message on coming back to it", async () => {
    const root = await show("#/chat");
    await go("#/groceries");
    vi.mocked(root.scrollTo).mockClear();
    await go("#/chat");
    expect(root.scrollTo).toHaveBeenCalled();
    expect(root.scrollTo).toHaveBeenLastCalledWith({ top: 3000 });
  });

  it("opens another page at its top", async () => {
    const root = await show("#/chat");
    vi.mocked(root.scrollTo).mockClear();
    await go("#/groceries");
    expect(root.scrollTo).toHaveBeenLastCalledWith(0, 0);
  });
});
