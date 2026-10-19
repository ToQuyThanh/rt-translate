<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import TextBlock from "./lib/TextBlock.svelte";
  import ConfigView from "./lib/ConfigView.svelte";
  import { TONES } from "./lib/prompts";
  import { languageName, type Settings, type Snapshot, type Turn } from "./lib/types";

  type View = "desk" | "config";

  let view = $state<View>("desk");
  let settings = $state<Settings>({
    targetLanguage: "English",
    myLanguage: "Vietnamese",
    systemPrompt: TONES[0].prompt,
    direction: "auto",
    watchClipboard: true,
  });
  let history = $state<Turn[]>([]);
  let status = $state("Starting…");
  let compose = $state("");
  let composeOut = $state("");
  let focusId = $state<number | null>(null);
  let busy = $state(false);
  let selectedHistory = $state(false);
  let jevKey = $state("");
  let deepseekKey = $state("");
  let jevKeySet = $state(false);
  let deepseekKeySet = $state(false);
  let historyVisible = $state(true);
  let copied = $state<"in" | "out" | null>(null);
  let dirty = $state(false);
  let reduceMotion = $state(
    typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );

  let copyTimer: ReturnType<typeof setTimeout> | undefined;

  // A picked history item wins. Otherwise show the newest turn, so a reload does not
  // blank the desk. Only "skip to live" clears the selection and the newest turn.
  const focused = $derived<Turn | null>(
    selectedHistory
      ? (history.find((turn) => turn.id === focusId) ?? null)
      : (history.find((turn) => turn.id === focusId) ?? history.at(-1) ?? null),
  );
  const myLanguage = $derived(settings.myLanguage.trim() || "your language");
  const customerLanguage = $derived(settings.targetLanguage.trim() || "the customer language");
  const manual = $derived(settings.direction !== "auto");
  const skipped = $derived(focused ? focused.skipped && !focused.translation : false);
  const inTranslation = $derived(Boolean(focused?.translation));
  const dotState = $derived(
    busy ? "" : skipped || (manual && !focused) || (!settings.watchClipboard && !focused) ? "skipped" : "",
  );
  const statusLabel = $derived(
    manual && !focused ? "Manual mode · paste to translate"
    : !settings.watchClipboard && !focused ? "Watching off · use Ctrl+Alt+C"
    : focused ? (focused.translation ? "Showing history item" : "Copied text was not translated")
    : history.length > 0 && history.at(-1)?.translation ? "Translated · ready to paste"
    : "Watching clipboard · last copy skipped",
  );

  function upsert(turn: Turn) {
    const index = history.findIndex((item) => item.id === turn.id);
    history = index === -1 ? [...history, turn] : history.map((item) => (item.id === turn.id ? turn : item));
    focusId = turn.id;
    selectedHistory = false;
  }

  function chooseView(next: View) {
    view = next;
    if (next === "desk") dirty = false;
  }

  async function save() {
    try {
      settings = await invoke<Settings>("set_settings", { settings });
      dirty = false;
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    }
  }

  async function commitConfig() {
    await save();
    if (jevKey.trim() || deepseekKey.trim()) await saveKeys();
    chooseView("desk");
  }

  function markDirty() {
    dirty = true;
  }

  async function swapLanguages() {
    const mine = settings.myLanguage;
    settings.myLanguage = settings.targetLanguage;
    settings.targetLanguage = mine;
    await save();
  }

  async function setMode(next: "auto" | "manual") {
    if ((next === "manual") === manual) return;
    settings.direction = next === "manual" ? "customer" : "auto";
    await save();
  }

  function pickHistory(index: number) {
    const newestFirst = [...history].reverse();
    const turn = newestFirst[index];
    if (!turn) return;
    if (selectedHistory && focusId === turn.id) {
      selectedHistory = false;
    } else {
      focusId = turn.id;
      selectedHistory = true;
    }
  }

  async function translateCompose() {
    const text = compose.trim();
    if (!text || busy) return;
    busy = true;
    try {
      const turn = await invoke<Turn>("translate_text", { text, force: false });
      upsert(turn);
      composeOut = turn.translation ?? turn.error ?? "";
      compose = "";
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }

  async function translateAnyway() {
    if (!focused || busy) return;
    busy = true;
    try {
      upsert(await invoke<Turn>("translate_text", { text: focused.source, force: true }));
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }

  async function readClipboard() {
    if (busy) return;
    busy = true;
    try {
      upsert(await invoke<Turn>("translate_clipboard"));
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }

  async function copyText(which: "in" | "out", text: string | null | undefined) {
    if (!text) return;
    try {
      await invoke("copy_reply", { text });
      copied = which;
      clearTimeout(copyTimer);
      copyTimer = setTimeout(() => (copied = null), 1400);
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    }
  }

  async function saveKeys() {
    busy = true;
    try {
      const snap = await invoke<Snapshot>("save_keys", { jevKey, deepseekKey });
      jevKeySet = snap.jevKeySet;
      deepseekKeySet = snap.deepseekKeySet;
      jevKey = "";
      deepseekKey = "";
      status = "Keys saved next to the app.";
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }

  async function useTone(id: string) {
    const tone = TONES.find((item) => item.id === id);
    if (!tone) return;
    settings.systemPrompt = tone.prompt;
    markDirty();
  }

  async function clearHistory() {
    await invoke("clear_history");
    history = [];
    focusId = null;
    selectedHistory = false;
    status = "History cleared.";
  }

  function onShellKey(event: KeyboardEvent) {
    if (!(event.ctrlKey || event.metaKey)) return;
    if (event.key === "Enter" && view === "desk") {
      event.preventDefault();
      void translateCompose();
      return;
    }
    if (event.key.toLowerCase() === "b" && view === "desk") {
      event.preventDefault();
      historyVisible = !historyVisible;
      return;
    }
    if (event.key === ",") {
      event.preventDefault();
      chooseView(view === "desk" ? "config" : "desk");
      return;
    }
    if (event.key === "s" && view === "config") {
      event.preventDefault();
      void commitConfig();
    }
  }

  function onDraftKey(event: KeyboardEvent) {
    if (event.key === "Enter" && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      void translateCompose();
    }
  }

  onMount(() => {
    const stops: Array<() => void> = [];
    const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
    const onMotion = () => {
      reduceMotion = motion.matches;
    };
    motion.addEventListener("change", onMotion);
    void (async () => {
      try {
        const snap = await invoke<Snapshot>("get_state");
        settings = snap.settings;
        history = snap.history;
        focusId = snap.history.at(-1)?.id ?? null;
        jevKeySet = snap.jevKeySet;
        deepseekKeySet = snap.deepseekKeySet;
      } catch (error) {
        status = error instanceof Error ? error.message : String(error);
      }
      stops.push(await listen<Turn>("turn", (event) => upsert(event.payload)));
      stops.push(await listen<string>("status", (event) => (status = event.payload)));
    })();
    return () => {
      motion.removeEventListener("change", onMotion);
      stops.forEach((stop) => stop());
      clearTimeout(copyTimer);
    };
  });
</script>

<svelte:window onkeydown={onShellKey} />

<div class="app">
  <header class="header">
    <h1 class="brand">rt-translate</h1>

    <div class="pair" aria-label="Language pair">
      <button
        type="button"
        title="My language. Open Config to change it."
        onclick={() => chooseView("config")}
      >
        {myLanguage}
      </button>
      <button type="button" class="swap" title="Swap the two languages" onclick={swapLanguages}>
        <svg viewBox="0 0 20 20" aria-hidden="true">
          <path d="M4 7h11M12 3.5 15.5 7 12 10.5M16 13H5M8 9.5 4.5 13 8 16.5" />
        </svg>
        <span class="sr-only">Swap</span>
      </button>
      <button
        type="button"
        title="Customer language. Open Config to change it."
        onclick={() => chooseView("config")}
      >
        {customerLanguage}
      </button>
    </div>

    <div class="segments" role="group" aria-label="Mode">
      <button type="button" aria-pressed={!manual} disabled={view !== "desk"} onclick={() => setMode("auto")}>Auto</button>
      <button type="button" aria-pressed={manual} disabled={view !== "desk"} onclick={() => setMode("manual")}>Manual</button>
    </div>

    <div class="segments views" role="group" aria-label="Window">
      <button type="button" aria-pressed={view === "desk"} onclick={() => chooseView("desk")}>Desk</button>
      <button type="button" aria-pressed={view === "config"} onclick={() => chooseView("config")}>Config</button>
    </div>

    <div class="spacer"></div>

    {#if view === "desk"}
      <div class="status" aria-live="polite">
        <span class="dot" class:skipped={dotState === "skipped"}></span>
        <span class="label" title={status}>{busy ? "Translating…" : statusLabel}</span>
      </div>

      <button type="button" class="btn quiet" onclick={() => (historyVisible = !historyVisible)}>
        {historyVisible ? "Hide history" : `History (${history.length})`}
      </button>
    {:else}
      <div class="status" aria-live="polite">
        <span class="dot" class:skipped={!jevKeySet || !deepseekKeySet}></span>
        <span class="label">{jevKeySet && deepseekKeySet ? "Keys saved beside the app" : "A key is missing"}</span>
      </div>
      <button type="button" class="btn primary sm" disabled={busy} onclick={commitConfig}>
        {busy ? "Saving…" : "Save changes"}
      </button>
      <button type="button" class="btn quiet" onclick={() => chooseView("desk")}>Back to desk</button>
    {/if}
  </header>

  {#if view === "desk"}
    <div class="body">
      <div class="desk">
        <section class="panel incoming" aria-label="Incoming">
          <div class="column source">
            <div class="head">
              <p class="eyebrow">Copied text</p>
              <div class="spacer"></div>
              {#if focused}
                <span class="badge">{languageName(focused.detectedLanguage)}</span>
                <span class="badge" class:warning={focused.skipped} class:navy={!focused.skipped}>
                  {focused.skipped ? "Not a message" : "Message"}
                </span>
                {#if focused.actionConfidence > 0}
                  <span class="confidence">{Math.round(focused.actionConfidence * 100)}% sure</span>
                {/if}
              {/if}
            </div>

            {#if focused}
              {#key focused.id}
                <div class="box plain" in:fade={{ duration: reduceMotion ? 0 : 120 }}>
                  <TextBlock text={focused.source} />
                </div>
              {/key}
            {:else}
              <div class="box plain">
                <p class="placeholder">
                  Copy a message and it lands here. Or press Read clipboard to check what is on it now.
                </p>
              </div>
            {/if}
          </div>

          <div class="column reply" class:skipped>
            <div class="head">
              <p class="eyebrow">Reply to paste</p>
              <div class="spacer"></div>
              {#if focused?.translation}
                <button type="button" class="btn secondary sm" onclick={() => copyText("in", focused?.translation)}>
                  {copied === "in" ? "Copied" : "Copy"}
                </button>
              {:else}
                <button type="button" class="btn quiet" disabled={busy} onclick={readClipboard}>Read clipboard</button>
              {/if}
            </div>

            {#if focused?.error}
              <div class="box outlined"><p class="error">{focused.error}</p></div>
            {:else if inTranslation}
              <div class="box outlined">
                <TextBlock text={focused?.translation ?? ""} />
              </div>
            {:else}
              <div class="skipped-note">
                <h3>{focused ? "Left untranslated" : "Nothing in yet"}</h3>
                <p>
                  {focused
                    ? "Jev read this as a user action, not a message. It looked like a click or a copy, not something to say."
                    : `Copy a message from the customer and the ${customerLanguage} reply appears here, ready to paste.`}
                </p>
                {#if focused}
                  <button type="button" class="btn primary md" disabled={busy} onclick={translateAnyway}>
                    Translate anyway
                  </button>
                {/if}
              </div>
            {/if}
          </div>
        </section>

        <section class="panel compose" aria-label="Write your reply">
          <div class="head">
            <p class="eyebrow">Write your reply</p>
            <span class="hint">Write in {myLanguage}, it comes out in {customerLanguage}, ready to paste.</span>
            <div class="spacer"></div>
            <span class="kbd">Ctrl + Enter</span>
            <button type="button" class="btn secondary sm" onclick={() => copyText("out", composeOut)}>
              {copied === "out" ? "Copied" : "Copy"}
            </button>
            <button
              type="button"
              class="btn primary sm"
              disabled={busy || compose.trim().length === 0}
              onclick={translateCompose}
            >
              {busy ? "Translating…" : "Translate"}
            </button>
          </div>

          <div class="grid">
            <textarea
              bind:value={compose}
              placeholder="Write the reply in your language."
              onkeydown={onDraftKey}
            ></textarea>
            <div class="box out">
              {#if composeOut}
                <TextBlock text={composeOut} />
              {:else}
                <p class="placeholder">{customerLanguage} translation appears here.</p>
              {/if}
            </div>
          </div>
        </section>
      </div>

      {#if historyVisible}
        <aside class="history" aria-label="History" in:fade={{ duration: reduceMotion ? 0 : 120 }}>
          <div class="history-head">
            <div class="row">
              <p class="eyebrow">History</p>
              <span class="count">{history.length} turns</span>
            </div>
            <p class="hint">Recent turns are sent as context with the next translation. Cleared when you close the app.</p>
          </div>
          <div class="history-list">
            {#if history.length === 0}
              <p class="history-empty">No turns yet.</p>
            {:else}
              {#each [...history].reverse() as turn, index (turn.id)}
                <button
                  type="button"
                  class="history-item"
                  class:selected={selectedHistory && turn.id === focusId}
                  aria-current={selectedHistory && turn.id === focusId ? "true" : undefined}
                  onclick={() => pickHistory(index)}
                >
                  <span class="meta">
                    <span class="dir">{languageName(turn.detectedLanguage)} → {turn.outputLanguage}</span>
                    <span class="time">{new Date(turn.createdMs).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" })}</span>
                  </span>
                  <span class="src">{turn.source}</span>
                </button>
              {/each}
            {/if}
          </div>
        </aside>
      {/if}
    </div>
  {:else}
    <div class="body" in:fade={{ duration: reduceMotion ? 0 : 120 }}>
      <ConfigView
        bind:settings
        bind:jevKey
        bind:deepseekKey
        {jevKeySet}
        {deepseekKeySet}
        {busy}
        {dirty}
        tones={TONES}
        onchange={markDirty}
        onclear={clearHistory}
      />
    </div>
  {/if}
</div>

<style>
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    padding: 0;
    margin: -1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    border: 0;
  }
</style>
