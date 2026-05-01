import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./App.css";

type Role = "user" | "assistant";

interface ChatMessage {
  role: Role;
  content: string;
}

interface ChatSettings {
  model: string;
}

export default function App() {
  const [messages, setMessages] = useState<ChatMessage[]>([]);
  const [input, setInput] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [activeModel, setActiveModel] = useState<string | null>(null);
  const scrollRef = useRef<HTMLDivElement>(null);
  const inputRef = useRef<HTMLTextAreaElement>(null);

  useLayoutEffect(() => {
    const el = scrollRef.current;
    if (el) {
      el.scrollTop = el.scrollHeight;
    }
  }, [messages, loading]);

  useEffect(() => {
    void (async () => {
      try {
        const s = await invoke<ChatSettings>("get_chat_settings");
        setActiveModel(s.model);
      } catch {
        setActiveModel("?");
      }
    })();
  }, []);

  useEffect(() => {
    const win = getCurrentWindow();
    void win.setFocus();
    inputRef.current?.focus();

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        void win.hide();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const send = useCallback(async () => {
    const text = input.trim();
    if (!text || loading) return;

    setError(null);
    setInput("");
    const nextMessages: ChatMessage[] = [...messages, { role: "user", content: text }];
    setMessages(nextMessages);
    setLoading(true);

    try {
      const reply = await invoke<string>("send_chat", {
        messages: nextMessages,
      });
      setMessages((prev) => [...prev, { role: "assistant", content: reply }]);
    } catch (e) {
      const msg = typeof e === "string" ? e : e instanceof Error ? e.message : String(e);
      setError(msg);
      setMessages(nextMessages);
    } finally {
      setLoading(false);
      inputRef.current?.focus();
    }
  }, [input, loading, messages]);

  const onKeyDownInput = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      void send();
    }
  };

  return (
    <div className="app">
      <header className="header">
        <div className="header-brand">
          <span className="title">AI Popup</span>
          {activeModel !== null && (
            <span className="model-tag" title="From OPENAI_MODEL, or default gpt-4o-mini">
              {activeModel}
            </span>
          )}
        </div>
        <div className="header-actions">
          <button
            type="button"
            className="btn ghost"
            onClick={() => {
              setMessages([]);
              setError(null);
            }}
            disabled={loading}
          >
            Clear
          </button>
        </div>
      </header>

      <div className="messages" ref={scrollRef}>
        {messages.length === 0 && !loading && (
          <p className="hint">Type a message. Enter to send, Shift+Enter for newline. Esc to hide.</p>
        )}
        {messages.map((m, i) => (
          <div key={i} className={`bubble ${m.role}`}>
            <div className="bubble-label">{m.role === "user" ? "You" : "Assistant"}</div>
            <div className="bubble-text">{m.content}</div>
          </div>
        ))}
        {loading && (
          <div className="bubble assistant loading-bubble">
            <div className="bubble-label">Assistant</div>
            <div className="bubble-text muted">Thinking…</div>
          </div>
        )}
      </div>

      {error && <div className="error-banner">{error}</div>}

      <footer className="footer">
        <textarea
          ref={inputRef}
          className="input"
          rows={3}
          placeholder="Message…"
          value={input}
          disabled={loading}
          onChange={(e) => setInput(e.target.value)}
          onKeyDown={onKeyDownInput}
        />
        <button type="button" className="btn primary" onClick={() => void send()} disabled={loading || !input.trim()}>
          Send
        </button>
      </footer>
    </div>
  );
}
