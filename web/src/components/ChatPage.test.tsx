import { afterEach, describe, expect, it, vi } from "vitest";
import { act, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  ChatPage,
  landingOn,
  linkedApproval,
  linkedArtifact,
  linkedConversation,
  linkedPanel,
  panelStatus,
} from "@/components/ChatPage";
import { ApiError, api } from "@/lib/api";
import type {
  Artifact,
  ArtifactDetail,
  ArtifactList,
  ArtifactRef,
  Conversation,
  ConversationSummary,
  PendingApproval,
  Turn,
} from "@/lib/api";

const MINUTE = 60_000;
const ago = (ms: number) => new Date(Date.now() - ms).toISOString();

function summary(id: number, title: string, rest: Partial<ConversationSummary> = {}) {
  return {
    id,
    title,
    started_at: ago(10 * MINUTE),
    last_at: ago(MINUTE),
    turns: 1,
    spoken: false,
    pinned_at: null,
    ...rest,
  } satisfies ConversationSummary;
}

function turn(said: string, reply: string, rest: Partial<Turn> = {}): Turn {
  return { at: ago(MINUTE), said, reply, via: "app", room: null, by: null, proposal: null, ...rest };
}

const CURTAINS = summary(42, "Make an automation that reminds me to close the curtains", {
  last_at: ago(2 * MINUTE),
  turns: 2,
  spoken: true,
});
const MILK = summary(7, "Add milk to the list", { last_at: ago(26 * 60 * MINUTE) });

const CURTAINS_TURNS: Turn[] = [
  turn("Is anyone home?", "Only you, Sir."),
  turn("make an automation that reminds me to close the curtains", "… Shall I save it?", {
    via: "voice",
    room: "living_room",
    proposal: { sentence: 'When it is 30 minutes after sunset, say "Please close the curtains".' },
  }),
];

function conversationOf(s: ConversationSummary, turns: Turn[]): Conversation {
  return { id: s.id, title: s.title, started_at: s.started_at, last_at: s.last_at, turns };
}

/** `sendChat` as the server does it: the turn lands in `id`, where the
    refetch after it will find it. */
function reply(conversations: Record<number, Conversation>, id: number, answer: string) {
  return async (text: string) => {
    const old = conversations[id] ?? conversationOf(summary(id, text), []);
    conversations[id] = { ...old, turns: [...old.turns, turn(text, answer)] };
    return { reply: answer, conversation_id: id };
  };
}

/** A WebSocket that only the test speaks through. */
class FakeSocket {
  static last: FakeSocket | null = null;
  onopen: (() => void) | null = null;
  onmessage: ((m: { data: string }) => void) | null = null;
  onclose: (() => void) | null = null;
  constructor() {
    FakeSocket.last = this;
  }
  close() {}
}

function frame(event: object) {
  act(() => FakeSocket.last!.onmessage!({ data: JSON.stringify(event) }));
}

const NOTHING_SAVED: ArtifactList = { artifacts: [], assistant: "claude" };

function artifact(id: number, title: string, rest: Partial<Artifact> = {}): Artifact {
  return {
    id,
    kind: "document",
    title,
    summary: "",
    pinned: false,
    archived: false,
    notify: true,
    status: "ready",
    status_text: null,
    error: null,
    created_at: ago(MINUTE),
    updated_at: ago(MINUTE),
    current_revision: 1,
    preview: { lines: [] },
    ...rest,
  };
}

function show(
  list: ConversationSummary[],
  conversations: Record<number, Conversation> = {},
  saved: ArtifactList = NOTHING_SAVED,
  client = new QueryClient({ defaultOptions: { queries: { retry: false } } }),
) {
  vi.stubGlobal("WebSocket", FakeSocket);
  if (!vi.isMockFunction(api.artifacts)) vi.spyOn(api, "artifacts").mockResolvedValue(saved);
  if (!vi.isMockFunction(api.approvals))
    vi.spyOn(api, "approvals").mockResolvedValue({ approvals: [] });
  if (!vi.isMockFunction(api.approvalHistory))
    vi.spyOn(api, "approvalHistory").mockResolvedValue({ entries: [], next: null, kept: true });
  vi.spyOn(api, "conversations").mockResolvedValue(list);
  vi.spyOn(api, "conversation").mockImplementation(async (id) => {
    if (!conversations[id]) throw new ApiError("no such conversation", 404);
    return conversations[id];
  });
  render(
    <QueryClientProvider client={client}>
      <ChatPage />
    </QueryClientProvider>,
  );
}

async function openPanel() {
  fireEvent.click(await screen.findByRole("button", { name: "Open Niles" }));
  return within(await screen.findByRole("dialog", { name: "Niles" }));
}

const field = () => screen.getByRole("textbox", { name: "Message Niles" });

function type(text: string) {
  fireEvent.change(field(), { target: { value: text } });
  fireEvent.keyDown(field(), { key: "Enter" });
}

describe("landingOn", () => {
  const now = Date.parse("2026-10-14T12:00:00Z");
  const at = (ms: number) => new Date(now - ms).toISOString();

  it("opens the latest conversation while it is still going", () => {
    expect(landingOn([summary(3, "a", { last_at: at(4 * MINUTE) })], now)).toBe(3);
  });

  it("opens a new chat after five quiet minutes", () => {
    expect(landingOn([summary(3, "a", { last_at: at(5 * MINUTE) })], now)).toBeNull();
  });

  it("opens a new chat when there is nothing yet", () => {
    expect(landingOn([], now)).toBeNull();
  });
});

describe("panelStatus", () => {
  const now = new Date("2026-10-14T12:00:00Z");

  it("is thinking while a reply is on its way", () => {
    expect(panelStatus(true, [summary(1, "a")], undefined, now)).toBe("Thinking…");
  });

  it("says when Niles was last talked to", () => {
    const last = summary(1, "a", { last_at: new Date(now.getTime() - 5 * MINUTE).toISOString() });
    expect(panelStatus(false, [last], undefined, now)).toBe("Last talked 5 minutes ago");
  });

  it("says what is being written in the background", () => {
    const working = artifact(1, "Thailand travel plan", {
      status: "working",
      status_text: "Writing your Thailand travel plan…",
    });
    expect(panelStatus(false, [summary(1, "a")], [working], now)).toBe(
      "✍️ Writing your Thailand travel plan…",
    );
    expect(panelStatus(false, [], [artifact(2, "Notes")], now)).toBe("Ready");
  });

  it("is ready when nothing has been said yet", () => {
    expect(panelStatus(false, [], undefined, now)).toBe("Ready");
    expect(panelStatus(false, undefined, undefined, now)).toBe("Ready");
  });
});

describe("linkedArtifact", () => {
  it("is the artifact a notification's link names", () => {
    expect(linkedArtifact("#/chat?artifact=12")).toBe(12);
  });

  it("is nothing without one, or with one that is not an id", () => {
    expect(linkedArtifact("#/chat")).toBeNull();
    expect(linkedArtifact("#/chat?artifact=")).toBeNull();
    expect(linkedArtifact("#/chat?artifact=abc")).toBeNull();
    expect(linkedArtifact("#/chat?artifact=-3")).toBeNull();
  });
});

describe("linkedPanel", () => {
  it("is the Approvals tab a waiting notification links to, and nothing else", () => {
    expect(linkedPanel("#/chat?panel=approvals")).toBe("approvals");
    expect(linkedPanel("#/chat")).toBeNull();
    expect(linkedPanel("#/chat?panel=saved")).toBeNull();
  });
});

describe("linkedConversation", () => {
  it("is the conversation Vault's activity links to, and nothing else", () => {
    expect(linkedConversation("#/chat?conversation=12")).toBe(12);
    expect(linkedConversation("#/chat")).toBeNull();
    expect(linkedConversation("#/chat?conversation=abc")).toBeNull();
    expect(linkedConversation("#/chat?conversation=-1")).toBeNull();
  });
});

describe("linkedApproval", () => {
  it("is the approval a notification's link names", () => {
    expect(linkedApproval("#/chat?approval=a1")).toBe("a1");
  });

  it("is nothing without one, or with an empty one", () => {
    expect(linkedApproval("#/chat")).toBeNull();
    expect(linkedApproval("#/chat?approval=")).toBeNull();
  });
});

describe("ChatPage", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
  });

  it("opens the panel on an artifact from its card in the chat", async () => {
    const card: ArtifactRef = {
      id: 9,
      kind: "document",
      title: "Thailand travel plan",
      summary: "Two weeks in March",
      status: "ready",
      preview: { lines: [{ text: "Bangkok", style: "bullet" }] },
    };
    show([CURTAINS], {
      42: conversationOf(CURTAINS, [
        turn("plan our Thailand trip", "I'm putting it together."),
        turn("", "Thailand travel plan is ready.", { artifacts: [card] }),
      ]),
    });
    const plan: ArtifactDetail = {
      ...artifact(9, "Thailand travel plan", { summary: "Two weeks in March" }),
      content: { markdown: "# Thailand\n\n- Bangkok" },
      revisions: [{ n: 1, reason: "First draft", author: "claude", at: ago(MINUTE) }],
    };
    vi.spyOn(api, "artifact").mockResolvedValue(plan);

    fireEvent.click(await screen.findByRole("button", { name: "Open Thailand travel plan" }));
    const dialog = within(await screen.findByRole("dialog", { name: "Niles" }));
    expect(dialog.getByRole("tab", { name: "Saved" })).toHaveAttribute("aria-selected", "true");
    expect(
      await dialog.findByRole("heading", { name: "Thailand travel plan" }),
    ).toBeInTheDocument();
    expect(dialog.getByRole("heading", { name: "Thailand" })).toBeInTheDocument();
    expect(api.artifact).toHaveBeenCalledWith(9);

    fireEvent.click(dialog.getByRole("button", { name: "Saved" }));
    expect(await dialog.findByText(/Nothing saved yet/)).toBeInTheDocument();
  });

  it("has an Approvals tab counting what waits, answered from there", async () => {
    vi.spyOn(api, "approvals").mockResolvedValue({
      approvals: [
        {
          id: "a1",
          title: "Let Linear create issue?",
          subtitle: "Linear",
          icon: "linear",
          fields: [{ label: "Title", value: "WLED presets" }],
          body: null,
          allow_conversation: true,
          status: "pending",
          outcome: null,
          tool: "Linear",
          summary: "Title: WLED presets",
          conversation_id: 42,
          asked_at: ago(MINUTE),
          expires_at: ago(-59 * MINUTE),
          via: "app",
        },
      ],
    });
    const decide = vi.spyOn(api, "decideHeld").mockResolvedValue({ reply: "Done." });
    show([CURTAINS], { 42: conversationOf(CURTAINS, CURTAINS_TURNS) });
    const dialog = await openPanel();
    const tab = await dialog.findByRole("tab", { name: "Approvals, 1 waiting" });
    fireEvent.click(tab);
    fireEvent.click(await dialog.findByRole("button", { name: "Allow once" }));
    await waitFor(() => expect(decide).toHaveBeenCalledWith("a1", "once", null));
  });

  it("opens the artifact a notification's link names, and puts the address back", async () => {
    window.history.replaceState(null, "", "#/chat?artifact=9");
    vi.spyOn(api, "artifact").mockResolvedValue({
      ...artifact(9, "Thailand travel plan"),
      content: { markdown: "# Thailand" },
      revisions: [],
    });
    show([MILK]);
    const dialog = within(await screen.findByRole("dialog", { name: "Niles" }));
    expect(
      await dialog.findByRole("heading", { name: "Thailand travel plan" }),
    ).toBeInTheDocument();
    expect(api.artifact).toHaveBeenCalledWith(9);
    expect(window.location.hash).toBe("#/chat");
  });

  const CARD = {
    id: "a1",
    title: "Let Linear create issue?",
    subtitle: "Linear",
    icon: "linear",
    fields: [{ label: "Title", value: "WLED presets" }],
    body: null,
    allow_conversation: true,
    status: "pending" as const,
    outcome: null,
  };

  function waiting(rest: Partial<PendingApproval> = {}): PendingApproval {
    return {
      ...CARD,
      tool: "Linear",
      summary: "Title: WLED presets",
      conversation_id: 7,
      asked_at: ago(MINUTE),
      expires_at: ago(-59 * MINUTE),
      via: "app",
      ...rest,
    };
  }

  it("looks up a notification even when the pending cache is still fresh", async () => {
    window.history.replaceState(null, "", "#/chat?approval=a1");
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false, staleTime: 2_000 } },
    });
    client.setQueryData(["approvals", "pending"], { approvals: [] });
    vi.spyOn(api, "approvals").mockResolvedValue({ approvals: [waiting()] });
    show(
      [MILK],
      { 7: conversationOf(MILK, [turn("file it", "Waiting.", { approval: CARD })]) },
      NOTHING_SAVED,
      client,
    );
    expect(await screen.findByRole("region", { name: CARD.title })).toHaveAttribute(
      "aria-current",
      "true",
    );
    expect(api.conversation).toHaveBeenCalledWith(7);
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
  });

  it("does not let an older approval lookup replace a newer notification link", async () => {
    window.history.replaceState(null, "", "#/chat?approval=a1");
    let finish!: (value: { approvals: PendingApproval[] }) => void;
    vi.spyOn(api, "approvals").mockReturnValue(
      new Promise((resolve) => { finish = resolve; }),
    );
    vi.spyOn(api, "artifact").mockResolvedValue({
      ...artifact(9, "Thailand travel plan"),
      content: { markdown: "# Thailand" },
      revisions: [],
    });
    show([MILK], {
      7: conversationOf(MILK, [turn("file it", "Waiting.", { approval: CARD })]),
    });
    await screen.findByRole("textbox", { name: "Message Niles" });
    act(() => {
      window.history.replaceState(null, "", "#/chat?artifact=9");
      window.dispatchEvent(new HashChangeEvent("hashchange"));
    });
    await screen.findByRole("heading", { name: "Thailand travel plan" });
    await act(async () => { finish({ approvals: [waiting()] }); });
    expect(screen.getByRole("dialog", { name: "Niles" })).toBeInTheDocument();
    expect(screen.getByRole("heading", { name: "Thailand travel plan" })).toBeInTheDocument();
    expect(api.conversation).not.toHaveBeenCalledWith(7);
  });

  it("opens the conversation an approval's notification leads to, with its card drawn out, and puts the address back", async () => {
    window.history.replaceState(null, "", "#/chat?approval=a1");
    vi.spyOn(api, "approvals").mockResolvedValue({ approvals: [waiting()] });
    show(
      [CURTAINS, summary(7, "Email jakob", { last_at: ago(MINUTE) })],
      {
        7: conversationOf(summary(7, "Email jakob"), [
          turn("email jakob", "It's ready for you to check.", { approval: CARD }),
        ]),
      },
    );
    expect(
      await screen.findByRole("region", { name: "Let Linear create issue?" }),
    ).toHaveAttribute("aria-current", "true");
    expect(api.conversation).toHaveBeenCalledWith(7);
    expect(window.location.hash).toBe("#/chat");
  });

  it("opens Approvals with the card drawn out for one asked aloud", async () => {
    window.history.replaceState(null, "", "#/chat?approval=a1");
    vi.spyOn(api, "approvals").mockResolvedValue({
      approvals: [waiting({ conversation_id: null, via: "voice" })],
    });
    show([CURTAINS], { 42: conversationOf(CURTAINS, CURTAINS_TURNS) });
    const dialog = within(await screen.findByRole("dialog", { name: "Niles" }));
    expect(await dialog.findByRole("tab", { name: "Approvals, 1 waiting" })).toHaveAttribute(
      "aria-selected",
      "true",
    );
    expect(
      await dialog.findByRole("region", { name: "Let Linear create issue?" }),
    ).toHaveAttribute("aria-current", "true");
    expect(window.location.hash).toBe("#/chat");
  });

  it("finds one no longer waiting in the history", async () => {
    window.history.replaceState(null, "", "#/chat?approval=a1");
    vi.spyOn(api, "approvals").mockResolvedValue({ approvals: [] });
    vi.spyOn(api, "approvalHistory").mockResolvedValue({
      entries: [
        {
          id: 1,
          approval: "a1",
          tool: "Linear",
          icon: "linear",
          title: "Let Linear create issue?",
          summary: "Title: WLED presets",
          status: "allowed",
          decision: "once",
          outcome: "Done",
          decided_via: "app",
          asked_via: "app",
          asked_at: ago(2 * MINUTE),
          decided_at: ago(MINUTE),
          conversation_id: 7,
        },
      ],
      next: null,
      kept: true,
    });
    show([CURTAINS], {
      7: conversationOf(summary(7, "Email jakob"), [
        turn("email jakob", "It's ready for you to check.", { approval: CARD }),
      ]),
    });
    await screen.findByRole("region", { name: "Let Linear create issue?" });
    expect(api.conversation).toHaveBeenCalledWith(7);
    expect(window.location.hash).toBe("#/chat");
  });

  it("sends this device's push address with an answer, and takes its notification off here", async () => {
    const live = { data: { approval: "a1" }, close: vi.fn() };
    const registration = {
      pushManager: {
        getSubscription: async () => ({ endpoint: "https://push.example/me" }),
      },
      getNotifications: vi.fn(async () => [live]),
    };
    Object.defineProperty(navigator, "serviceWorker", {
      configurable: true,
      value: { getRegistration: async () => registration },
    });
    try {
      vi.spyOn(api, "decideApproval").mockResolvedValue({ reply: "Done." });
      const asked = summary(7, "Email jakob", { last_at: ago(MINUTE) });
      show([asked], {
        7: conversationOf(asked, [
          turn("email jakob", "It's ready for you to check.", { approval: CARD }),
        ]),
      });
      fireEvent.click(await screen.findByRole("button", { name: "Allow once" }));
      await waitFor(() =>
        expect(api.decideApproval).toHaveBeenCalledWith(7, "a1", "once", "https://push.example/me"),
      );
      await waitFor(() => expect(live.close).toHaveBeenCalled());
    } finally {
      Reflect.deleteProperty(navigator, "serviceWorker");
    }
  });

  it("shows the answer and Niles working while an Allow is on its way", async () => {
    vi.spyOn(api, "decideApproval").mockReturnValue(new Promise(() => {}));
    const asked = summary(7, "Email jakob", { last_at: ago(MINUTE) });
    show([asked], {
      7: conversationOf(asked, [
        turn("email jakob", "It's ready for you to check.", { approval: CARD }),
      ]),
    });
    fireEvent.click(await screen.findByRole("button", { name: "Allow once" }));
    await waitFor(() =>
      expect(screen.getByLabelText("Niles is answering")).toBeInTheDocument(),
    );
    // The answer bubble sits next to the still-waiting card's button.
    expect(screen.getAllByText("Allow once")).toHaveLength(2);
  });

  const LOGIN_REQUEST = {
    id: "r1",
    label: "Shop",
    site: "https://shop.example",
    status: "waiting" as const,
    login: null,
  };

  const SAVED_LOGIN = {
    id: 42,
    label: "Shop",
    origins: ["https://shop.example"],
    username: "majse",
    last_used: null,
    signed_in: false,
    authenticator: false,
  };

  /** The card's flow end to end: its form posts to /me/logins, and the
      chat is told the new login's id — never its values. */
  async function addLoginFromCard() {
    const sendChat = vi.spyOn(api, "sendChat").mockRejectedValue(new Error("must not be called"));
    const addLogin = vi.spyOn(api, "addLogin").mockResolvedValue(SAVED_LOGIN);
    const loginAdded = vi.spyOn(api, "loginAdded").mockResolvedValue({ reply: "Added a login" });
    const asked = summary(7, "Order printer ink", { last_at: ago(MINUTE) });
    show([asked], {
      7: conversationOf(asked, [
        turn("order printer ink", "The shop wants a login before I can check out.", {
          login_request: LOGIN_REQUEST,
        }),
      ]),
    });
    fireEvent.click(await screen.findByRole("button", { name: "Add login" }));
    fireEvent.change(await screen.findByLabelText("Username"), {
      target: { value: "majse" },
    });
    fireEvent.change(screen.getByLabelText("Password"), { target: { value: "hunter2-secret" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() =>
      expect(loginAdded).toHaveBeenCalledWith(7, "r1", 42),
    );
    expect(addLogin).toHaveBeenCalledWith({
      label: "Shop",
      origins: ["https://shop.example"],
      username: "majse",
      password: "hunter2-secret",
    });
    return { sendChat, loginAdded };
  }

  it("adds a login from its card without sending the values through the chat", async () => {
    const { sendChat, loginAdded } = await addLoginFromCard();
    expect(sendChat).not.toHaveBeenCalled();
    // Ids alone reach the chat endpoint: neither value is anywhere in
    // its calls.
    const calls = JSON.stringify(vi.mocked(loginAdded).mock.calls);
    expect(calls).not.toContain("majse");
    expect(calls).not.toContain("hunter2-secret");
  });

  it("shows 'Added a login' while the next turn runs", async () => {
    vi.spyOn(api, "loginAdded").mockReturnValue(new Promise(() => {}));
    const asked = summary(7, "Order printer ink", { last_at: ago(MINUTE) });
    vi.spyOn(api, "addLogin").mockResolvedValue(SAVED_LOGIN);
    show([asked], {
      7: conversationOf(asked, [
        turn("order printer ink", "The shop wants a login before I can check out.", {
          login_request: LOGIN_REQUEST,
        }),
      ]),
    });
    fireEvent.click(await screen.findByRole("button", { name: "Add login" }));
    fireEvent.change(await screen.findByLabelText("Username"), {
      target: { value: "majse" },
    });
    fireEvent.change(screen.getByLabelText("Password"), { target: { value: "hunter2-secret" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await waitFor(() => expect(screen.getByText("Added a login")).toBeInTheDocument());
  });

  const CODE_REQUEST = {
    id: "c1",
    label: "Shop",
    site: "https://shop.example",
    status: "waiting" as const,
  };

  it("enters a code from its card, never through the chat", async () => {
    const sendChat = vi.spyOn(api, "sendChat").mockRejectedValue(new Error("must not be called"));
    const enterCode = vi.spyOn(api, "enterCode").mockResolvedValue({ reply: "Entered a code" });
    const asked = summary(7, "Order printer ink", { last_at: ago(MINUTE) });
    show([asked], {
      7: conversationOf(asked, [
        turn("order printer ink", "Shop sent the person a code to finish signing in.", {
          code_request: CODE_REQUEST,
        }),
      ]),
    });
    fireEvent.change(await screen.findByLabelText("Code"), { target: { value: "493817" } });
    fireEvent.click(screen.getByRole("button", { name: "Enter code" }));
    await waitFor(() => expect(enterCode).toHaveBeenCalledWith(7, "c1", "493817"));
    expect(sendChat).not.toHaveBeenCalled();
    // The code reaches the card's route and nothing else.
    const calls = JSON.stringify(vi.mocked(enterCode).mock.calls);
    expect(calls).toContain("493817");
    expect(sendChat.mock.calls).toHaveLength(0);
  });

  it("shows 'Entered a code' while the next turn runs, never the code", async () => {
    // A promise the test never settles: the next turn is still running.
    // (The executor form: this Node has no Promise.withResolvers yet.)
    vi.spyOn(api, "enterCode").mockReturnValue(new Promise(() => {}));
    const asked = summary(7, "Order printer ink", { last_at: ago(MINUTE) });
    show([asked], {
      7: conversationOf(asked, [
        turn("order printer ink", "Shop sent the person a code to finish signing in.", {
          code_request: CODE_REQUEST,
        }),
      ]),
    });
    fireEvent.change(await screen.findByLabelText("Code"), { target: { value: "493817" } });
    fireEvent.click(screen.getByRole("button", { name: "Enter code" }));
    await waitFor(() => expect(screen.getByText("Entered a code")).toBeInTheDocument());
    expect(screen.queryByText(/493817/)).toBeNull();
  });

  it("shows the job being written in the status line, as the stream says", async () => {
    const working = artifact(3, "Thailand travel plan", {
      status: "working",
      status_text: "Writing your Thailand travel plan…",
    });
    // What the server would answer now: nothing, until the job starts.
    let now: ArtifactList = NOTHING_SAVED;
    vi.spyOn(api, "artifacts").mockImplementation(async () => now);
    show([MILK]);
    const dialog = await openPanel();
    expect(dialog.getByRole("status")).toHaveTextContent("Last talked yesterday");
    await waitFor(() => expect(FakeSocket.last?.onmessage).toBeTruthy());

    now = { artifacts: [working], assistant: "claude" };
    frame({
      type: "artifact_changed",
      id: 3,
      kind: "document",
      title: "Thailand travel plan",
      status: "working",
      status_text: "Writing your Thailand travel plan…",
    });
    await waitFor(() =>
      expect(dialog.getByRole("status")).toHaveTextContent(
        "✍️ Writing your Thailand travel plan…",
      ),
    );
    fireEvent.click(dialog.getByRole("tab", { name: "Saved" }));
    expect(await dialog.findByText("being written…")).toBeInTheDocument();

    now = { artifacts: [{ ...working, status: "ready", status_text: null }], assistant: "claude" };
    frame({
      type: "artifact_changed",
      id: 3,
      kind: "document",
      title: "Thailand travel plan",
      status: "ready",
      status_text: null,
    });
    await waitFor(() =>
      expect(dialog.getByRole("status")).toHaveTextContent("Last talked yesterday"),
    );
  });

  it("says in Saved that Claude or ChatGPT makes these, when neither is on", async () => {
    show([MILK], {}, { artifacts: [], assistant: null });
    const dialog = await openPanel();
    fireEvent.click(dialog.getByRole("tab", { name: "Saved" }));
    expect(await dialog.findByText(/Claude or ChatGPT makes these/)).toBeInTheDocument();
    expect(
      dialog.getByRole("link", { name: "Switch one on in Settings → Voice & AI" }),
    ).toBeInTheDocument();
  });

  it("lists past conversations, marking the spoken ones", async () => {
    show([CURTAINS, MILK], { 42: conversationOf(CURTAINS, CURTAINS_TURNS) });
    const dialog = await openPanel();
    const rows = within(dialog.getByRole("list", { name: "Conversations" })).getAllByRole("listitem");
    expect(rows).toHaveLength(2);

    expect(within(rows[0]).getByText(CURTAINS.title)).toBeInTheDocument();
    expect(within(rows[0]).getByRole("img", { name: "Said to a satellite" })).toBeInTheDocument();
    expect(within(rows[0]).getByText(/2 minutes ago · 2 turns/)).toBeInTheDocument();

    expect(within(rows[1]).getByText(MILK.title)).toBeInTheDocument();
    expect(within(rows[1]).queryByRole("img", { name: "Said to a satellite" })).toBeNull();
    expect(within(rows[1]).getByText(/yesterday · 1 turn/)).toBeInTheDocument();
  });

  it("opens on the latest conversation while it is still going", async () => {
    show([CURTAINS, MILK], { 42: conversationOf(CURTAINS, CURTAINS_TURNS) });
    expect(await screen.findByText("Only you, Sir.")).toBeInTheDocument();
    expect(api.conversation).toHaveBeenCalledWith(42);
  });

  it("opens a conversation from the list, with the room of each spoken turn", async () => {
    show([MILK], { 7: conversationOf(MILK, [turn("add milk to the list", "Milk is on the list.")]) });
    // MILK is a day old, so the tab opens on an empty chat.
    const dialog = await openPanel();
    expect(api.conversation).not.toHaveBeenCalled();
    fireEvent.click(dialog.getByText(MILK.title));

    expect(await screen.findByText("Milk is on the list.")).toBeInTheDocument();
    expect(screen.queryByText("Living room")).toBeNull();
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
  });

  it("starts a new chat from the panel, and closes it", async () => {
    const conversations = { 42: conversationOf(CURTAINS, CURTAINS_TURNS) };
    show([CURTAINS], conversations);
    const send = vi.spyOn(api, "sendChat").mockImplementation(reply(conversations, 44, "Hello."));
    await screen.findByText("Only you, Sir.");

    const dialog = await openPanel();
    fireEvent.click(dialog.getByRole("button", { name: "New chat" }));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(screen.queryByText("Only you, Sir.")).toBeNull();
    type("hello");
    await waitFor(() => expect(send).toHaveBeenCalledTimes(1));
    expect(send.mock.calls[0][1]).toEqual({ new: true });
  });

  it("says Niles is thinking while a reply is on its way", async () => {
    show([MILK]);
    vi.spyOn(api, "sendChat").mockReturnValue(new Promise(() => {}));
    const before = await openPanel();
    expect(before.getByText("Last talked yesterday")).toBeInTheDocument();
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());

    type("Is anyone home?");
    const during = await openPanel();
    expect(during.getByRole("status")).toHaveTextContent("Thinking…");
  });

  it("stops the message being answered and gives it back to fix", async () => {
    show([MILK]);
    let hungUp = false;
    vi.spyOn(api, "sendChat").mockImplementation(
      (_text, _target, _files, signal) =>
        new Promise((_, reject) => {
          signal?.addEventListener("abort", () => {
            hungUp = true;
            reject(new DOMException("aborted", "AbortError"));
          });
        }),
    );
    const stopChat = vi.spyOn(api, "stopChat").mockResolvedValue({ stopped: 1 });
    await screen.findByRole("button", { name: "Open Niles" });
    type("Turn off every light in the house");

    fireEvent.click(await screen.findByRole("button", { name: "Stop Niles" }));
    expect(hungUp).toBe(true);
    expect(stopChat).toHaveBeenCalled();
    expect(await screen.findByText("Stopped. Your message is back in the field.")).toBeInTheDocument();
    expect(field()).toHaveValue("Turn off every light in the house");
    // A stop is not an error, and nothing waits on any more.
    expect(screen.queryByText(/aborted/)).toBeNull();
    expect(screen.queryByRole("button", { name: "Stop Niles" })).toBeNull();
  });

  it("shows the room a turn was spoken in", async () => {
    show([CURTAINS], { 42: conversationOf(CURTAINS, CURTAINS_TURNS) });
    expect(await screen.findByText("Living room")).toBeInTheDocument();
    expect(screen.getAllByText(/Shall I save it\?/)).toHaveLength(1);
  });

  it("starts a new conversation from an empty chat", async () => {
    const conversations: Record<number, Conversation> = {};
    show([MILK], conversations);
    const send = vi.spyOn(api, "sendChat").mockImplementation(reply(conversations, 43, "Nobody, Sir."));
    await screen.findByRole("button", { name: "Open Niles" });
    type("Is anyone home?");

    await waitFor(() => expect(send).toHaveBeenCalledTimes(1));
    expect(send.mock.calls[0][0]).toBe("Is anyone home?");
    expect(send.mock.calls[0][1]).toEqual({ new: true });
    expect(await screen.findByText("Nobody, Sir.")).toBeInTheDocument();
  });

  it("carries on the conversation on screen", async () => {
    const conversations = { 42: conversationOf(CURTAINS, CURTAINS_TURNS) };
    show([CURTAINS], conversations);
    const send = vi.spyOn(api, "sendChat").mockImplementation(reply(conversations, 42, "Done."));
    await screen.findByText("Only you, Sir.");

    type("and the kitchen lights?");
    await waitFor(() => expect(send).toHaveBeenCalledTimes(1));
    expect(send.mock.calls[0][1]).toEqual({ conversation_id: 42 });
    expect(await screen.findByText("Done.")).toBeInTheDocument();
    expect(screen.getByText("Only you, Sir.")).toBeInTheDocument();
  });

  it("sends the files with the message and shows them on the turn at once", async () => {
    const conversations: Record<number, Conversation> = {};
    show([MILK], conversations);
    const kept = { id: 3, kind: "image" as const, name: "plant.jpg", size: 8 };
    const send = vi.spyOn(api, "sendChat").mockImplementation(async (text, _target, files) => {
      void files;
      const old = conversations[47] ?? conversationOf(summary(47, text), []);
      conversations[47] = {
        ...old,
        turns: [...old.turns, turn(text, "A fern.", { attachments: [kept] })],
      };
      return { reply: "A fern.", conversation_id: 47, attachments: [kept], via: undefined };
    });
    await screen.findByRole("button", { name: "Open Niles" });

    const file = new File([new Uint8Array(8)], "plant.jpg", { type: "image/jpeg" });
    fireEvent.drop(field(), { dataTransfer: { files: [file] } });
    fireEvent.keyDown(field(), { key: "Enter" });

    await waitFor(() => expect(send).toHaveBeenCalledTimes(1));
    expect(send.mock.calls[0][0]).toBe("");
    expect(send.mock.calls[0][1]).toEqual({ new: true });
    expect(send.mock.calls[0][2]).toEqual([file]);
    // The optimistic turn carries what the reply returned, so the
    // photo is there before the refetch lands.
    const img = await screen.findByRole("img", { name: "plant.jpg" });
    expect(img).toHaveAttribute("src", "/chat/conversations/47/attachments/3");
  });

  it("sends the next message to the conversation the last one landed in", async () => {
    const conversations: Record<number, Conversation> = {};
    show([], conversations);
    const send = vi.spyOn(api, "sendChat").mockImplementation(reply(conversations, 45, "Yes, Sir."));
    await screen.findByRole("button", { name: "Open Niles" });

    type("hello");
    expect(await screen.findByText("Yes, Sir.")).toBeInTheDocument();
    type("and again");
    await waitFor(() => expect(send).toHaveBeenCalledTimes(2));
    expect(send.mock.calls[1][1]).toEqual({ conversation_id: 45 });
  });

  it("names the assistant that did not answer a message just sent", async () => {
    const conversations: Record<number, Conversation> = {};
    show([], conversations);
    const answered = reply(conversations, 46, "Nobody, Sir.");
    vi.spyOn(api, "sendChat").mockImplementation(async (text) => ({
      ...(await answered(text)),
      fallback: "ChatGPT is not signed in",
      fallback_from: "chatgpt" as const,
    }));
    await screen.findByRole("button", { name: "Open Niles" });
    type("Is anyone home?");
    expect(
      await screen.findByText("Answered without ChatGPT — ChatGPT is not signed in"),
    ).toBeInTheDocument();
  });

  it("goes back to a new chat on New chat", async () => {
    const conversations = { 42: conversationOf(CURTAINS, CURTAINS_TURNS) };
    show([CURTAINS], conversations);
    const send = vi.spyOn(api, "sendChat").mockImplementation(reply(conversations, 44, "Hello."));
    await screen.findByText("Only you, Sir.");

    fireEvent.click(screen.getByRole("button", { name: "New chat" }));
    expect(screen.queryByText("Only you, Sir.")).toBeNull();
    type("hello");
    await waitFor(() => expect(send).toHaveBeenCalledTimes(1));
    expect(send.mock.calls[0][1]).toEqual({ new: true });
  });

  it("answers a proposal for the turn that made it, then shows what came of it", async () => {
    const conversations = { 42: conversationOf(CURTAINS, CURTAINS_TURNS) };
    show([CURTAINS], conversations);
    const answer = vi.spyOn(api, "answerProposal").mockImplementation(async () => {
      conversations[42] = conversationOf(CURTAINS, [
        ...CURTAINS_TURNS,
        turn("Yes", "Saved. When it is 30 minutes after sunset…"),
      ]);
      return { reply: "Saved. When it is 30 minutes after sunset…" };
    });

    fireEvent.click(await screen.findByRole("button", { name: "Save" }));
    await waitFor(() => expect(answer).toHaveBeenCalledTimes(1));
    expect(answer.mock.calls[0]).toEqual([42, 1, true]);

    expect(await screen.findByText("Saved. When it is 30 minutes after sunset…")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Save" })).toBeNull();
    expect(screen.queryByRole("button", { name: "Don't save" })).toBeNull();
  });

  it("says no to a proposal", async () => {
    show([CURTAINS], { 42: conversationOf(CURTAINS, CURTAINS_TURNS) });
    const answer = vi
      .spyOn(api, "answerProposal")
      .mockResolvedValue({ reply: "All right, I won't save it." });
    fireEvent.click(await screen.findByRole("button", { name: "Don't save" }));
    await waitFor(() => expect(answer).toHaveBeenCalledTimes(1));
    expect(answer.mock.calls[0]).toEqual([42, 1, false]);
  });

  it("asks before deleting a conversation", async () => {
    show([CURTAINS, MILK], { 42: conversationOf(CURTAINS, CURTAINS_TURNS) });
    const remove = vi.spyOn(api, "deleteConversation").mockResolvedValue(undefined);
    await screen.findByText("Only you, Sir.");
    const dialog = await openPanel();
    const row = dialog.getByText(MILK.title).closest("li")!;
    fireEvent.click(within(row).getByRole("button", { name: "More" }));
    fireEvent.click(await screen.findByRole("menuitem", { name: "Delete" }));

    expect(remove).not.toHaveBeenCalled();
    expect(await dialog.findByText("Delete this conversation?")).toBeInTheDocument();
    expect(dialog.getByText(MILK.title)).toBeInTheDocument();

    fireEvent.click(dialog.getByRole("button", { name: "Delete" }));
    await waitFor(() => expect(remove).toHaveBeenCalledTimes(1));
    expect(remove.mock.calls[0][0]).toBe(7);
    // The list is asked again, and the one on screen stays.
    await waitFor(() => expect(api.conversations).toHaveBeenCalledTimes(2));
    expect(screen.getByText("Only you, Sir.")).toBeInTheDocument();
  });

  it("pins a conversation and asks for the list again", async () => {
    show([CURTAINS, MILK]);
    const pin = vi.spyOn(api, "pinConversation").mockResolvedValue(undefined);
    const dialog = await openPanel();
    const row = dialog.getByText(MILK.title).closest("li")!;
    fireEvent.click(within(row).getByRole("button", { name: "Pin" }));
    await waitFor(() => expect(pin).toHaveBeenCalledWith(7));
    await waitFor(() => expect(api.conversations).toHaveBeenCalledTimes(2));
  });

  it("shows pinned conversations under their own heading, and unpins one", async () => {
    show([summary(7, MILK.title, { pinned_at: ago(MINUTE) }), CURTAINS]);
    const unpin = vi.spyOn(api, "unpinConversation").mockResolvedValue(undefined);
    const dialog = await openPanel();
    const pinned = within(await dialog.findByRole("list", { name: "Pinned conversations" }));
    expect(pinned.getByText(MILK.title)).toBeInTheDocument();
    expect(pinned.queryByText(CURTAINS.title)).toBeNull();
    expect(dialog.getByText("Recent")).toBeInTheDocument();
    const recent = within(dialog.getByRole("list", { name: "Conversations" }));
    expect(recent.getByText(CURTAINS.title)).toBeInTheDocument();

    fireEvent.click(pinned.getByRole("button", { name: "Unpin" }));
    await waitFor(() => expect(unpin).toHaveBeenCalledWith(7));
  });

  it("renames a conversation in place, saving on Enter, and asks for the list again", async () => {
    show([CURTAINS, MILK]);
    const rename = vi.spyOn(api, "renameConversation").mockResolvedValue(undefined);
    const dialog = await openPanel();
    const row = dialog.getByText(MILK.title).closest("li")!;
    fireEvent.click(within(row).getByRole("button", { name: "More" }));
    fireEvent.click(await screen.findByRole("menuitem", { name: "Rename" }));

    const name = await dialog.findByRole("textbox", { name: "Conversation name" });
    expect(name).toHaveValue(MILK.title);
    expect(name).toHaveAttribute("maxLength", "60");
    await waitFor(() => expect(name).toHaveFocus());
    fireEvent.change(name, { target: { value: "  Groceries " } });
    fireEvent.keyDown(name, { key: "Enter" });

    await waitFor(() => expect(rename).toHaveBeenCalledTimes(1));
    expect(rename).toHaveBeenCalledWith(7, "Groceries");
    expect(dialog.queryByRole("textbox", { name: "Conversation name" })).toBeNull();
    await waitFor(() => expect(api.conversations).toHaveBeenCalledTimes(2));
  });

  it("saves on leaving the field, and sends an emptied name to get the automatic one back", async () => {
    show([MILK]);
    const rename = vi.spyOn(api, "renameConversation").mockResolvedValue(undefined);
    const dialog = await openPanel();
    fireEvent.click(dialog.getByRole("button", { name: "More" }));
    fireEvent.click(await screen.findByRole("menuitem", { name: "Rename" }));
    const name = await dialog.findByRole("textbox", { name: "Conversation name" });
    fireEvent.change(name, { target: { value: "" } });
    fireEvent.blur(name);
    await waitFor(() => expect(rename).toHaveBeenCalledWith(7, ""));
  });

  it("keeps the name when Escape gives up the rename", async () => {
    show([MILK]);
    const rename = vi.spyOn(api, "renameConversation").mockResolvedValue(undefined);
    const dialog = await openPanel();
    fireEvent.click(dialog.getByRole("button", { name: "More" }));
    fireEvent.click(await screen.findByRole("menuitem", { name: "Rename" }));
    const name = await dialog.findByRole("textbox", { name: "Conversation name" });
    fireEvent.change(name, { target: { value: "Something else" } });
    fireEvent.keyDown(name, { key: "Escape" });

    expect(await dialog.findByText(MILK.title)).toBeInTheDocument();
    expect(dialog.queryByRole("textbox", { name: "Conversation name" })).toBeNull();
    expect(rename).not.toHaveBeenCalled();
  });

  it("shows no headings when nothing is pinned", async () => {
    show([CURTAINS, MILK]);
    const dialog = await openPanel();
    await dialog.findByText(MILK.title);
    expect(dialog.queryByText("Pinned")).toBeNull();
    expect(dialog.queryByText("Recent")).toBeNull();
  });

  it("keeps a conversation when the delete is called off", async () => {
    show([MILK]);
    const remove = vi.spyOn(api, "deleteConversation").mockResolvedValue(undefined);
    const dialog = await openPanel();
    fireEvent.click(dialog.getByRole("button", { name: "More" }));
    fireEvent.click(await screen.findByRole("menuitem", { name: "Delete" }));
    fireEvent.click(await dialog.findByRole("button", { name: "Keep it" }));
    expect(await dialog.findByText(MILK.title)).toBeInTheDocument();
    expect(remove).not.toHaveBeenCalled();
  });
});
