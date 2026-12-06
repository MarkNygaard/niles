import { afterEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { ChatView } from "@/components/ChatView";
import type { ChatViewProps, ShownTurn } from "@/components/ChatView";

function turn(said: string, reply: string, rest: Partial<ShownTurn> = {}): ShownTurn {
  return {
    at: "2026-10-14T12:00:00Z",
    said,
    reply,
    via: "app",
    room: null,
    by: null,
    proposal: null,
    ...rest,
  };
}

function renderChat(props: Partial<ChatViewProps> = {}) {
  const handlers = { onSend: vi.fn(), onNew: vi.fn(), onOpenPanel: vi.fn(), onAnswer: vi.fn() };
  render(<ChatView turns={[]} {...handlers} {...props} />);
  return handlers;
}

const field = () => screen.getByRole("textbox", { name: "Message Niles" });

const PLAN = {
  id: 9,
  kind: "document",
  title: "Thailand travel plan",
  summary: "Two weeks in March",
  status: "ready" as const,
  preview: {
    lines: [
      { text: "Thailand, two weeks", style: "heading" as const },
      { text: "Bangkok", style: "bullet" as const },
      { text: "Book flights", style: "check" as const, checked: true },
      { text: "Ferry to Koh Tao", style: "check" as const, checked: false },
    ],
  },
};

describe("ChatView", () => {
  it("shows an artifact a reply made as a card with its first lines, and opens it", () => {
    const onOpenArtifact = vi.fn();
    renderChat({
      turns: [turn("plan our Thailand trip", "Here it is.", { artifacts: [PLAN] })],
      onOpenArtifact,
    });
    const card = screen.getByRole("button", { name: "Open Thailand travel plan" });
    expect(card).toHaveTextContent("Two weeks in March");
    expect(card).toHaveTextContent("Thailand, two weeks");
    expect(card).toHaveTextContent("• Bangkok");
    expect(card).toHaveTextContent("☑ Book flights");
    // Three lines at most: a card, not the document.
    expect(card).not.toHaveTextContent("Ferry to Koh Tao");
    fireEvent.click(card);
    expect(onOpenArtifact).toHaveBeenCalledWith(9);
  });

  it("says a card's artifact is being written instead of its lines", () => {
    renderChat({
      turns: [
        turn("plan it", "I'm putting it together.", {
          artifacts: [{ ...PLAN, status: "working", preview: { lines: [] } }],
        }),
      ],
    });
    expect(screen.getByRole("button", { name: "Open Thailand travel plan" })).toHaveTextContent(
      "being written…",
    );
  });

  it("shows a turn nobody said anything in as Niles alone", () => {
    renderChat({ turns: [turn("", "Thailand travel plan is ready.", { artifacts: [PLAN] })] });
    expect(screen.getByText("Thailand travel plan is ready.")).toBeInTheDocument();
    const list = screen.getByRole("list", { name: "Conversation" });
    // The reply's bubble and the card; no empty bubble from the person.
    expect(list.querySelectorAll(".bg-primary")).toHaveLength(0);
  });

  it("shows both sides of the conversation", () => {
    renderChat({ turns: [turn("Is anyone home?", "Only you, Sir.")] });
    expect(screen.getByText("Is anyone home?")).toBeInTheDocument();
    expect(screen.getByText("Only you, Sir.")).toBeInTheDocument();
  });

  it("sends on Enter and empties the field", () => {
    const { onSend } = renderChat();
    fireEvent.change(field(), { target: { value: "  add milk to the list " } });
    fireEvent.keyDown(field(), { key: "Enter" });
    expect(onSend).toHaveBeenCalledWith("add milk to the list", []);
    expect(field()).toHaveValue("");
  });

  it("keeps Shift+Enter for a new line", () => {
    const { onSend } = renderChat();
    fireEvent.change(field(), { target: { value: "first line" } });
    fireEvent.keyDown(field(), { key: "Enter", shiftKey: true });
    expect(onSend).not.toHaveBeenCalled();
  });

  it("does not send while an answer is coming", () => {
    // One question at a time: the second would be asked without the
    // first answer in its context.
    const { onSend } = renderChat({ pending: "Is anyone home?" });
    fireEvent.change(field(), { target: { value: "and the lights?" } });
    fireEvent.keyDown(field(), { key: "Enter" });
    expect(onSend).not.toHaveBeenCalled();
    expect(screen.getByLabelText("Niles is answering")).toBeInTheDocument();
  });

  it("starts empty: no examples and no explanation", () => {
    renderChat();
    expect(screen.queryByText(/out loud works here too/)).toBeNull();
    expect(screen.getAllByRole("button").map((b) => b.getAttribute("aria-label"))).not.toContain(
      "What's on the shopping list?",
    );
    expect(screen.getByRole("list", { name: "Conversation" })).toBeEmptyDOMElement();
  });

  it("draws a reply's markdown, and shows what was typed as typed", () => {
    renderChat({
      turns: [turn("is **this** bold?", "It is **bold**.\n\n- the kitchen\n- the hallway")],
    });
    expect(screen.getByText("bold", { selector: "strong" })).toBeInTheDocument();
    expect(screen.getByText("the kitchen", { selector: "li" })).toBeInTheDocument();
    expect(screen.getByText("is **this** bold?")).toBeInTheDocument();
    expect(screen.queryByText(/\*\*bold\*\*/)).toBeNull();
  });

  it("keeps Niles at the top as the conversation scrolls", () => {
    renderChat({ turns: [turn("hi", "Good evening.")] });
    const row = screen.getByRole("button", { name: "Open Niles" }).parentElement!;
    expect(row.className).toContain("sticky");
    // The fading strip lets clicks through; the buttons in it take them.
    expect(row.className).toContain("pointer-events-none");
    expect(screen.getByRole("button", { name: "Open Niles" }).className).toContain(
      "pointer-events-auto",
    );
  });

  it("says when Claude wrote a reply", () => {
    renderChat({ turns: [turn("hi", "Good evening.", { by: "claude" })] });
    expect(screen.getByText("Claude")).toBeInTheDocument();
  });

  it("says why Claude did not answer", () => {
    renderChat({
      turns: [turn("hi", "Good evening.", { fallback: "Claude Code has no token" })],
    });
    expect(screen.getByText(/Answered without Claude — Claude Code has no token/)).toBeInTheDocument();
  });

  it("shows an assistant that gave up mid-research plainly, with no fallback note", () => {
    const gaveUp = "Niles ran out of steps looking into this. Ask again, or narrow the question.";
    renderChat({ turns: [turn("neck pillows on Amazon?", gaveUp)] });
    expect(screen.getByText(gaveUp)).toBeInTheDocument();
    expect(screen.queryByText(/Answered without/)).toBeNull();
    expect(screen.queryByText(/duration_api_ms/)).toBeNull();
  });

  it("says why Claude did not answer, in plain words", () => {
    renderChat({
      turns: [
        turn("hi", "Good evening.", {
          fallback: "Claude Code could not answer: it stopped (error_during_execution)",
        }),
      ],
    });
    expect(
      screen.getByText(
        "Answered without Claude — Claude Code could not answer: it stopped (error_during_execution)",
      ),
    ).toBeInTheDocument();
  });

  it("says when ChatGPT wrote a reply", () => {
    renderChat({ turns: [turn("hi", "Good evening.", { by: "chatgpt" })] });
    expect(screen.getByText("ChatGPT")).toBeInTheDocument();
    expect(screen.queryByText("Claude")).toBeNull();
  });

  it("names ChatGPT when it was ChatGPT that did not answer", () => {
    renderChat({
      turns: [
        turn("hi", "Good evening.", {
          fallback: "ChatGPT is not signed in",
          fallback_from: "chatgpt",
        }),
      ],
    });
    expect(
      screen.getByText("Answered without ChatGPT — ChatGPT is not signed in"),
    ).toBeInTheDocument();
  });

  it("starts a new chat", () => {
    const { onNew } = renderChat({ turns: [turn("hi", "Good evening.")] });
    fireEvent.click(screen.getByRole("button", { name: "New chat" }));
    expect(onNew).toHaveBeenCalled();
  });

  it("offers no new chat on one that is already empty", () => {
    renderChat();
    expect(screen.queryByRole("button", { name: "New chat" })).toBeNull();
  });

  it("opens Niles's panel from the avatar", () => {
    const { onOpenPanel } = renderChat();
    const avatar = screen.getByRole("button", { name: "Open Niles" });
    expect(avatar).toHaveAttribute("aria-expanded", "false");
    fireEvent.click(avatar);
    expect(onOpenPanel).toHaveBeenCalled();
  });

  it("says which room a spoken turn was said in", () => {
    renderChat({
      turns: [
        turn("turn on the lamp", "Done.", { via: "voice", room: "living_room" }),
        turn("and the kitchen?", "Done."),
      ],
    });
    expect(screen.getAllByText("Done.")).toHaveLength(2);
    // The typed one is not marked.
    expect(screen.getAllByText("Living room")).toHaveLength(1);
  });

  it("answers an approval card by its id, even after more was said", () => {
    const onDecide = vi.fn();
    const approval = {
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
    // A card waits an hour, so unlike a proposal it stays answerable
    // under later turns.
    renderChat({
      turns: [turn("file it", "It's waiting for you.", { approval }), turn("thanks", "Any time.")],
      onDecide,
    });
    fireEvent.click(screen.getByRole("button", { name: "Allow once" }));
    expect(onDecide).toHaveBeenCalledWith("a1", "once");
  });

  it("brings the card a notification led to into the middle of the screen", () => {
    const approval = {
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
    const handlers = { onSend: vi.fn(), onNew: vi.fn(), onOpenPanel: vi.fn(), onAnswer: vi.fn() };
    const root = document.body.appendChild(
      Object.assign(document.createElement("div"), { id: "root" }),
    );
    root.scrollTo = vi.fn();
    const rect = vi
      .spyOn(HTMLElement.prototype, "getBoundingClientRect")
      .mockImplementation(function (this: HTMLElement): DOMRect {
        return {
          top: this.dataset.approval === "a1" ? 900 : 0,
          height: this.dataset.approval === "a1" ? 100 : 0,
        } as DOMRect;
      });
    render(
      <ChatView
        turns={[turn("file it", "It's waiting for you.", { approval })]}
        highlight="a1"
        {...handlers}
      />,
      { container: root },
    );
    expect(root.scrollTo).toHaveBeenLastCalledWith({ top: 950 });
    expect(screen.getByRole("region", { name: "Let Linear create issue?" })).toHaveAttribute(
      "aria-current",
      "true",
    );
    rect.mockRestore();
    root.remove();
  });

  describe("the end of the conversation", () => {
    let grow = () => {};
    let watched: { target: Element; options?: ResizeObserverOptions }[] = [];
    const handlers = { onSend: vi.fn(), onNew: vi.fn(), onOpenPanel: vi.fn(), onAnswer: vi.fn() };

    afterEach(() => {
      vi.unstubAllGlobals();
      document.getElementById("root")?.remove();
    });

    // A conversation taller than the screen, with the list's resizes in
    // the test's hands: jsdom lays nothing out.
    function show(scrollTop: number) {
      watched = [];
      vi.stubGlobal(
        "ResizeObserver",
        class {
          constructor(changed: () => void) {
            grow = changed;
          }
          observe(target: Element, options?: ResizeObserverOptions) {
            watched.push({ target, options });
          }
          unobserve() {}
          disconnect() {}
        },
      );
      const root = document.body.appendChild(
        Object.assign(document.createElement("div"), { id: "root" }),
      );
      root.scrollTo = vi.fn();
      Object.defineProperty(root, "scrollHeight", { configurable: true, value: 2000 });
      Object.defineProperty(root, "clientHeight", { configurable: true, value: 800 });
      render(<ChatView turns={[turn("file it", "It's waiting for you.")]} {...handlers} />, {
        container: root,
      });
      root.scrollTop = scrollTop;
      fireEvent.scroll(root);
      vi.mocked(root.scrollTo).mockClear();
      // A card lands at the end: taller, with no new turn.
      Object.defineProperty(root, "scrollHeight", { configurable: true, value: 2300 });
      return root;
    }

    it("follows a card that lands while the person is at the end", () => {
      const root = show(1200);
      grow();
      expect(root.scrollTo).toHaveBeenLastCalledWith({ top: 2300 });
    });

    it("watches the room left for the tab bar, which comes back as the keyboard goes", () => {
      show(1200);
      // Its change is in padding, which only the border box shows.
      const spacer = watched.find((w) => w.target.getAttribute("aria-hidden") === "true");
      expect(spacer?.options).toEqual({ box: "border-box" });
    });

    it("opens another conversation at its newest message, even one as long", () => {
      const root = document.body.appendChild(
        Object.assign(document.createElement("div"), { id: "root" }),
      );
      root.scrollTo = vi.fn();
      Object.defineProperty(root, "scrollHeight", { configurable: true, value: 2000 });
      const { rerender } = render(
        <ChatView conversationId={1} turns={[turn("hi", "Good evening.")]} {...handlers} />,
        { container: root },
      );
      vi.mocked(root.scrollTo).mockClear();
      rerender(
        <ChatView conversationId={2} turns={[turn("lights off", "Done.")]} {...handlers} />,
      );
      expect(root.scrollTo).toHaveBeenLastCalledWith({ top: 2000 });
    });

    it("leaves the person where they are when they scrolled up to read", () => {
      const root = show(300);
      grow();
      expect(root.scrollTo).not.toHaveBeenCalled();
    });
  });

  describe("a proposal", () => {
    const proposal = { sentence: 'When it is 30 minutes after sunset, say "Close the curtains".' };
    const asked = turn("remind me to close the curtains", "… Shall I save it?", { proposal });

    it("can be saved, or not, from the last turn", () => {
      const { onAnswer } = renderChat({ turns: [turn("hi", "Good evening."), asked] });
      fireEvent.click(screen.getByRole("button", { name: "Save" }));
      expect(onAnswer).toHaveBeenLastCalledWith(1, true);
      fireEvent.click(screen.getByRole("button", { name: "Don't save" }));
      expect(onAnswer).toHaveBeenLastCalledWith(1, false);
    });

    it("shows the rule in full, and what it will not do, beside Save", () => {
      const in_full =
        "When:\n  1. There has been no motion in the hallway or the kitchen for 2 minutes\n" +
        "Do:\n  Turn off the kitchen lights\n  Turn off the hallway lights";
      const warning = "A run started by trigger 1 checks that the office window is closed.";
      const shown = { ...proposal, in_full, warnings: [warning] };
      renderChat({ turns: [turn("lights off", "Shall I save it?", { proposal: shown })] });
      const full = screen.getByLabelText("The rule in full");
      // Line by line, as the server wrote it.
      expect(full.textContent).toBe(in_full);
      expect(screen.getByText(warning)).toBeInTheDocument();
      expect(screen.getByRole("button", { name: "Save" })).toBeInTheDocument();
    });

    it("says nothing more for a proposal kept before it had the rule in full", () => {
      renderChat({ turns: [asked] });
      expect(screen.queryByLabelText("The rule in full")).toBeNull();
      expect(screen.getByRole("button", { name: "Save" })).toBeInTheDocument();
    });

    it("is not offered once another turn follows it", () => {
      renderChat({ turns: [asked, turn("Yes", "Saved.")] });
      expect(screen.queryByRole("button", { name: "Save" })).toBeNull();
      expect(screen.queryByRole("button", { name: "Don't save" })).toBeNull();
    });

    it("is not offered on a turn without one", () => {
      renderChat({ turns: [turn("hi", "Good evening.")] });
      expect(screen.queryByRole("button", { name: "Save" })).toBeNull();
    });
  });

  it("folds the field to one row while it is idle and empty, and opens it on a tap", () => {
    renderChat();
    const group = () => field().closest("[data-slot=input-group]");
    expect(group()).toHaveAttribute("data-collapsed");
    fireEvent.focus(field());
    expect(group()).not.toHaveAttribute("data-collapsed");
    fireEvent.blur(field());
    expect(group()).toHaveAttribute("data-collapsed");
  });

  it("keeps the field open while it holds a draft", () => {
    renderChat();
    fireEvent.focus(field());
    fireEvent.change(field(), { target: { value: "turn off the lights" } });
    fireEvent.blur(field());
    expect(field().closest("[data-slot=input-group]")).not.toHaveAttribute("data-collapsed");
  });

  it("gives the tab bar back when it unmounts mid-typing", () => {
    const { unmount } = render(
      <ChatView turns={[]} onSend={vi.fn()} onNew={vi.fn()} onOpenPanel={vi.fn()} onAnswer={vi.fn()} />,
    );
    fireEvent.focus(field());
    expect(document.documentElement.dataset.typing).toBe("");
    unmount();
    expect(document.documentElement.dataset.typing).toBeUndefined();
  });

  it("offers no microphone where the browser cannot record", () => {
    // jsdom, like an old browser, has no MediaRecorder.
    renderChat({ onDictate: vi.fn() });
    expect(screen.queryByRole("button", { name: "Dictate" })).toBeNull();
  });

  describe("with a microphone", () => {
    class FakeRecorder {
      static isTypeSupported = () => false;
      state = "inactive";
      mimeType = "audio/mp4";
      ondataavailable?: (e: { data: Blob }) => void;
      onstop?: () => void;
      start() {
        this.state = "recording";
      }
      stop() {
        this.state = "inactive";
        this.ondataavailable?.({ data: new Blob(["sound"], { type: "audio/mp4" }) });
        this.onstop?.();
      }
    }

    const track = { stop: vi.fn() };

    function withMicrophone() {
      vi.stubGlobal("MediaRecorder", FakeRecorder);
      Object.defineProperty(navigator, "mediaDevices", {
        configurable: true,
        value: { getUserMedia: vi.fn().mockResolvedValue({ getTracks: () => [track] }) },
      });
    }

    afterEach(() => {
      vi.unstubAllGlobals();
      Object.defineProperty(navigator, "mediaDevices", { configurable: true, value: undefined });
    });

    it("puts what was said in the field, to read before sending", async () => {
      withMicrophone();
      const onDictate = vi.fn().mockResolvedValue("add letmælk to the list");
      const { onSend } = renderChat({ onDictate });

      fireEvent.click(screen.getByRole("button", { name: "Dictate" }));
      fireEvent.click(await screen.findByRole("button", { name: "Stop dictating" }));

      expect(await screen.findByDisplayValue("add letmælk to the list")).toBeInTheDocument();
      expect(onDictate.mock.calls[0][0].type).toBe("audio/mp4");
      expect(onSend).not.toHaveBeenCalled();
      // And the phone stops showing the microphone as in use.
      expect(track.stop).toHaveBeenCalled();
    });

    /** A phone-wide screen, where the field folds to one row. */
    function onAPhone() {
      vi.stubGlobal("matchMedia", (query: string) => ({
        matches: query === "(max-width: 639.98px)",
        media: query,
        addEventListener: () => {},
        removeEventListener: () => {},
      }));
    }

    it("says to type or hold on a phone, and to chat once tapped", () => {
      withMicrophone();
      onAPhone();
      renderChat({ onDictate: vi.fn() });
      expect(field()).toHaveAttribute("placeholder", "Type or hold to talk");
      fireEvent.click(screen.getByTestId("hold-to-talk"));
      expect(field()).toHaveFocus();
      expect(field()).toHaveAttribute("placeholder", "Chat with Niles");
      expect(screen.queryByTestId("hold-to-talk")).toBeNull();
    });

    it("records while the field is held and puts what was said in it", async () => {
      withMicrophone();
      onAPhone();
      renderChat({ onDictate: vi.fn().mockResolvedValue("dim the kitchen") });
      const cover = screen.getByTestId("hold-to-talk");
      fireEvent.pointerDown(cover);
      await waitFor(() => expect(field()).toHaveAttribute("placeholder", "Listening…"));
      // Still one row under the finger.
      expect(screen.getByTestId("hold-to-talk")).toBe(cover);
      fireEvent.pointerUp(cover);
      expect(await screen.findByDisplayValue("dim the kitchen")).toBeInTheDocument();
      expect(field()).not.toHaveFocus();
    });

    it("keeps a computer's field as it was, with nothing to hold", () => {
      withMicrophone();
      renderChat({ onDictate: vi.fn() });
      expect(field()).toHaveAttribute("placeholder", "Chat with Niles");
      expect(screen.queryByTestId("hold-to-talk")).toBeNull();
    });

    it("says why when the transcriber fails", async () => {
      withMicrophone();
      renderChat({ onDictate: vi.fn().mockRejectedValue(new Error("could not transcribe that")) });
      fireEvent.click(screen.getByRole("button", { name: "Dictate" }));
      fireEvent.click(await screen.findByRole("button", { name: "Stop dictating" }));
      expect(await screen.findByText("could not transcribe that")).toBeInTheDocument();
    });
  });

  describe("attachments", () => {
    function image(name = "plant.jpg", size = 2048): File {
      return new File([new Uint8Array(size)], name, { type: "image/jpeg" });
    }

    it("has a paperclip that opens the file picker", () => {
      const click = vi.spyOn(HTMLInputElement.prototype, "click").mockImplementation(() => {});
      renderChat();
      fireEvent.click(screen.getByRole("button", { name: "Attach a file" }));
      expect(click).toHaveBeenCalled();
      click.mockRestore();
    });

    it("shows the drop zone while a file is over it, and a chip after", () => {
      const { onSend } = renderChat();
      // dragEnter bubbles from the field to the conversation's outer
      // div, the drop zone.
      fireEvent.dragEnter(field(), { dataTransfer: { types: ["Files"] } });
      expect(screen.getByText("Drop a photo or a PDF here")).toBeInTheDocument();
      fireEvent.drop(field(), { dataTransfer: { files: [image()] } });
      expect(screen.queryByText("Drop a photo or a PDF here")).toBeNull();
      expect(screen.getByTestId("attachment-chips")).toHaveTextContent("plant.jpg");
      expect(onSend).not.toHaveBeenCalled();
    });

    it("shows no drop zone for text dragged out of a reply", () => {
      renderChat();
      fireEvent.dragEnter(field(), { dataTransfer: { types: ["text/plain"] } });
      expect(screen.queryByText("Drop a photo or a PDF here")).toBeNull();
    });

    it("takes a file off the message by its chip's remove button", () => {
      renderChat();
      fireEvent.drop(field(), { dataTransfer: { files: [image()] } });
      fireEvent.click(screen.getByRole("button", { name: "Remove plant.jpg" }));
      expect(screen.queryByTestId("attachment-chips")).toBeNull();
    });

    it("sends a file with no words on it, and Send stays where the mic was", () => {
      class FakeRecorder {
        static isTypeSupported = () => false;
      }
      vi.stubGlobal("MediaRecorder", FakeRecorder);
      const { onSend } = renderChat({ onDictate: vi.fn() });
      fireEvent.drop(field(), { dataTransfer: { files: [image()] } });
      const send = screen.getByRole("button", { name: "Send" });
      expect(send).toBeEnabled();
      expect(screen.queryByRole("button", { name: "Dictate" })).toBeNull();
      fireEvent.click(send);
      expect(onSend).toHaveBeenCalledWith("", [expect.any(File)]);
      vi.unstubAllGlobals();
    });

    it("refuses a drop of a file that is not a photo or a PDF, in a sentence", () => {
      renderChat();
      const note = new File(["words"], "notes.txt", { type: "text/plain" });
      fireEvent.drop(field(), { dataTransfer: { files: [note] } });
      expect(screen.queryByTestId("attachment-chips")).toBeNull();
      expect(screen.getByText("notes.txt is not a photo or a PDF.")).toBeInTheDocument();
    });

    it("shows a turn's image from its own URL, and a PDF as a link out", () => {
      renderChat({
        conversationId: 9,
        turns: [
          turn("look at this", "A fern.", {
            attachments: [
              { id: 3, kind: "image", name: "plant.jpg", size: 2048, width: 1600, height: 1200 },
              { id: 4, kind: "pdf", name: "ticket.pdf", size: 88_000 },
            ],
          }),
        ],
      });
      const img = screen.getByRole("img", { name: "plant.jpg" });
      expect(img).toHaveAttribute("src", "/chat/conversations/9/attachments/3");
      const pdf = screen.getByRole("link", { name: "ticket.pdf" });
      expect(pdf).toHaveAttribute("href", "/chat/conversations/9/attachments/4");
      expect(pdf).toHaveAttribute("target", "_blank");
      expect(pdf).toHaveAttribute("rel", expect.stringContaining("noopener"));
    });

    it("shows the files of the message on its way", () => {
      renderChat({ pending: "look", pendingAttachments: [image("plant.jpg")] });
      expect(screen.getByTestId("attachment-chips")).toHaveTextContent("plant.jpg");
    });
  });
});
