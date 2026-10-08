<script lang="ts">
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { flip } from "svelte/animate";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import ReplyReveal from "./lib/ReplyReveal.svelte";
  import TextBlock from "./lib/TextBlock.svelte";
  import { TONES } from "./lib/prompts";
  import { languageName, type Settings, type Snapshot, type Turn } from "./lib/types";

  type View = "work" | "config";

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
  let focusId = $state<number | null>(null);
  let busy = $state(false);
  let toneId = $state("polite");
  let jevKey = $state("");
  let deepseekKey = $state("");
  let jevKeySet = $state(false);
  let deepseekKeySet = $state(false);
  let view = $state<View>("work");
  let menuOpen = $state(false);
  let menuButton = $state<HTMLButtonElement | null>(null);
  let menuEl = $state<HTMLDivElement | null>(null);
  let reduceMotion = $state(
    typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );

  const focused = $derived(history.find((turn) => turn.id === focusId) ?? history.at(-1) ?? null);
  const working = $derived(status.endsWith("…"));
  const motion = $derived(reduceMotion ? 0 : 220);
  const myLanguage = $derived(settings.myLanguage.trim() || "your language");
  const customerLanguage = $derived(settings.targetLanguage.trim() || "the customer language");
  const directionLabel = $derived(
    settings.direction === "customer" ? "Always the customer language" : settings.direction === "mine" ? "Always my language" : "Auto",
  );

  function upsert(turn: Turn) {
    const index = history.findIndex((item) => item.id === turn.id);
    history = index === -1 ? [...history, turn] : history.map((item) => (item.id === turn.id ? turn : item));
    focusId = turn.id;
  }

  function closeMenu(restoreFocus = false) {
    menuOpen = false;
    if (restoreFocus) menuButton?.focus();
  }

  function chooseView(next: View) {
    view = next;
    closeMenu(true);
  }

  function onMenuKey(event: KeyboardEvent) {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp" && event.key !== "Home" && event.key !== "End") return;
    const items = [...(menuEl?.querySelectorAll<HTMLButtonElement>("[role='menuitemradio']") ?? [])];
    if (items.length === 0) return;
    event.preventDefault();
    const index = items.indexOf(document.activeElement as HTMLButtonElement);
    const next =
      event.key === "Home" ? 0
      : event.key === "End" ? items.length - 1
      : event.key === "ArrowDown" ? (index + 1) % items.length
      : (index - 1 + items.length) % items.length;
    items[next]?.focus();
  }

  async function save() {
    settings = await invoke<Settings>("set_settings", { settings });
  }

  async function useTone(id: string) {
    const tone = TONES.find((item) => item.id === id);
    if (!tone) return;
    toneId = id;
    settings.systemPrompt = tone.prompt;
    await save();
  }

  async function translateCompose(force = false) {
    const text = compose.trim();
    if (!text) return;
    busy = true;
    view = "work";
    try {
      upsert(await invoke<Turn>("translate_text", { text, force }));
      if (!force) compose = "";
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }

  async function translateAgain(turn: Turn) {
    busy = true;
    try {
      upsert(await invoke<Turn>("translate_text", { text: turn.source, force: true }));
    } catch (error) {
      status = error instanceof Error ? error.message : String(error);
    } finally {
      busy = false;
    }
  }

  async function copyReply(text: string) {
    try {
      await invoke("copy_reply", { text });
      status = "Copied. Paste it to the customer. This copy will not be translated again.";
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

  async function clearHistory() {
    await invoke("clear_history");
    history = [];
    focusId = null;
  }

  $effect(() => {
    if (!menuOpen) return;
    const onPointer = (event: PointerEvent) => {
      const target = event.target as Node;
      if (menuEl?.contains(target) || menuButton?.contains(target)) return;
      menuOpen = false;
    };
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      event.preventDefault();
      closeMenu(true);
    };
    window.addEventListener("pointerdown", onPointer);
    window.addEventListener("keydown", onKey);
    queueMicrotask(() => menuEl?.querySelector<HTMLButtonElement>("[role='menuitemradio']")?.focus());
    return () => {
      window.removeEventListener("pointerdown", onPointer);
      window.removeEventListener("keydown", onKey);
    };
  });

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
        jevKeySet = snap.jevKeySet;
        deepseekKeySet = snap.deepseekKeySet;
        focusId = snap.history.at(-1)?.id ?? null;
        const match = TONES.find((tone) => tone.prompt === snap.settings.systemPrompt);
        toneId = match?.id ?? "custom";
      } catch (error) {
        status = error instanceof Error ? error.message : String(error);
      }
      stops.push(
        await listen<Turn>("turn", (event) => {
          upsert(event.payload);
        }),
      );
      stops.push(
        await listen<string>("status", (event) => {
          status = event.payload;
        }),
      );
    })();
    return () => {
      motion.removeEventListener("change", onMotion);
      stops.forEach((stop) => stop());
    };
  });
</script>

<div class="app">
  <header class="command">
    <div class="brand">
      <button
        type="button"
        class="menu-button"
        bind:this={menuButton}
        aria-haspopup="menu"
        aria-expanded={menuOpen}
        aria-controls="app-menu"
        onclick={() => (menuOpen = !menuOpen)}
      >
        <svg viewBox="0 0 16 16" aria-hidden="true">
          <path d="M2 4.25h12M2 8h12M2 11.75h12" />
        </svg>
        Menu
      </button>
      <div class="title">
        <h1>rt-translate</h1>
        <p>{myLanguage} to {customerLanguage}</p>
      </div>
    </div>
    <div class="live">
      <span class="pill quiet">{directionLabel}</span>
      <span class="dot" class:busy={working} class:off={!settings.watchClipboard && !working}></span>
      <span class="status">{status}</span>
    </div>
    {#if menuOpen}
      <div
        id="app-menu"
        class="menu"
        role="menu"
        aria-label="Window"
        bind:this={menuEl}
        onkeydown={onMenuKey}
        in:fly={{ y: reduceMotion ? 0 : 8, duration: reduceMotion ? 0 : 160 }}
        out:fade={{ duration: reduceMotion ? 0 : 100 }}
      >
        <button type="button" role="menuitemradio" aria-checked={view === "work"} onclick={() => chooseView("work")}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M3 3.5h10v7.5H3zM5 13h6" />
          </svg>
          Working
        </button>
        <button type="button" role="menuitemradio" aria-checked={view === "config"} onclick={() => chooseView("config")}>
          <svg viewBox="0 0 16 16" aria-hidden="true">
            <path d="M8 2.5v2M8 11.5v2M2.5 8h2M11.5 8h2M4.1 4.1l1.4 1.4M10.5 10.5l1.4 1.4M11.9 4.1 10.5 5.5M5.5 10.5 4.1 11.9" />
            <circle cx="8" cy="8" r="2.25" />
          </svg>
          Config
        </button>
      </div>
    {/if}
  </header>

  <div class="view-host">
    {#key view}
      {#if view === "work"}
        <div class="layout work" in:fly={{ y: reduceMotion ? 0 : 14, duration: motion }} out:fade={{ duration: reduceMotion ? 0 : 140 }}>
          <main class="stage">
            <div class="reading">
              {#if focused}
                {#key focused.id}
                  <section class="card" in:fly={{ y: reduceMotion ? 0 : 10, duration: motion }}>
                    <div class="card-head">
                      <h2>{focused.origin === "compose" ? "What you wrote" : "Copied text"}</h2>
                      <div class="meta">
                        <span class="pill">{languageName(focused.detectedLanguage)}</span>
                        <span class="pill" class:bad={focused.skipped}>
                          {focused.skipped ? "Not a message"
                          : focused.routeKind === "reply" ? `Reply in ${focused.outputLanguage}`
                          : `Meaning in ${focused.outputLanguage}`}
                        </span>
                        {#if focused.actionConfidence > 0}
                          <span class="pill">{Math.round(focused.actionConfidence * 100)}% sure</span>
                        {/if}
                      </div>
                    </div>
                    <TextBlock text={focused.source} class="source" />
                  </section>

                  <section class="card reply-card">
                    <h2>{focused.routeKind === "reply" ? "Paste this reply" : "Meaning"}</h2>
                    {#if focused.error}
                      <p class="error">{focused.error}</p>
                    {:else if focused.translation}
                      <ReplyReveal text={focused.translation} {reduceMotion}>
                        <div class="row">
                          <button type="button" class="primary" onclick={() => focused?.translation && copyReply(focused.translation)}>
                            Copy reply
                          </button>
                        </div>
                      </ReplyReveal>
                    {:else}
                      <p class="empty">Jev left this one untranslated. It looked like a click or a copy, not something to say.</p>
                      <div class="row">
                        <button type="button" disabled={busy} onclick={() => focused && translateAgain(focused)}>
                          Translate anyway
                        </button>
                      </div>
                    {/if}
                  </section>
                {/key}
              {:else}
                <section class="card waiting" in:fade={{ duration: motion }}>
                  <h2>Waiting</h2>
                  <p class="empty">Copy a message from a customer, or write below in {myLanguage}.</p>
                  <p class="hint">Ctrl+Alt+C reads the clipboard as {myLanguage} and puts the customer language back on the clipboard.</p>
                </section>
              {/if}
            </div>

            <section class="card compose">
              <h2>Write in {myLanguage}</h2>
              <textarea
                bind:value={compose}
                rows="3"
                placeholder="Write the reply in your language. The translation comes out in the customer language, ready to paste."
              ></textarea>
              <div class="row">
                <button type="button" class="primary" disabled={busy || compose.trim().length === 0} onclick={() => translateCompose(false)}>
                  Translate this
                </button>
              </div>
            </section>
          </main>

          <aside class="panel history-rail">
            <h2>History</h2>
            <p class="hint">The last turns travel with the next translation. They stay until you close the app.</p>
            {#if history.length === 0}
              <p class="empty">No turns yet.</p>
            {:else}
              <div class="history">
                {#each [...history].reverse() as turn (turn.id)}
                  <button
                    type="button"
                    class:current={turn.id === focused?.id}
                    onclick={() => (focusId = turn.id)}
                    in:fade={{ duration: motion }}
                    out:fade={{ duration: reduceMotion ? 0 : 120 }}
                    animate:flip={{ duration: motion }}
                  >
                    <strong>{turn.outputLanguage} · {languageName(turn.detectedLanguage)}</strong>
                    <span>{turn.translation ?? turn.error ?? turn.source}</span>
                  </button>
                {/each}
              </div>
            {/if}
          </aside>
        </div>
      {:else}
        <div class="layout config" in:fly={{ y: reduceMotion ? 0 : 14, duration: motion }} out:fade={{ duration: reduceMotion ? 0 : 140 }}>
          <div class="config-column">
            <section class="card">
              <h2>Languages</h2>
              <div class="fields">
                <label class="field">
                  My language
                  <input bind:value={settings.myLanguage} placeholder="Vietnamese, English, Français…" onblur={save} />
                </label>
                <label class="field">
                  Customer language
                  <input
                    bind:value={settings.targetLanguage}
                    placeholder="Paste a language, for example English or 日本語"
                    onblur={save}
                  />
                </label>
              </div>
              <p class="hint">
                Text in {myLanguage} becomes a reply in {customerLanguage}. Anything else is translated into {myLanguage} so you can read it.
              </p>
            </section>

            <section class="card">
              <h2>Direction</h2>
              <div class="choices">
                <label>
                  <input type="radio" bind:group={settings.direction} value="auto" onchange={save} />
                  <span>Auto. My language becomes the reply. Other languages become my language.</span>
                </label>
                <label>
                  <input type="radio" bind:group={settings.direction} value="customer" onchange={save} />
                  <span>Always write the reply in the customer language.</span>
                </label>
                <label>
                  <input type="radio" bind:group={settings.direction} value="mine" onchange={save} />
                  <span>Always show the meaning in my language.</span>
                </label>
              </div>
            </section>

            <section class="card span-2">
              <h2>Tone</h2>
              <div class="tones">
                {#each TONES as tone (tone.id)}
                  <button type="button" class:active={toneId === tone.id} onclick={() => useTone(tone.id)}>
                    {tone.label}
                  </button>
                {/each}
              </div>
              <label class="field">
                System prompt
                <textarea
                  bind:value={settings.systemPrompt}
                  rows="8"
                  onblur={() => {
                    toneId = "custom";
                    save();
                  }}
                ></textarea>
              </label>
            </section>

            <section class="card">
              <h2>Clipboard</h2>
              <label class="watch">
                <input type="checkbox" bind:checked={settings.watchClipboard} onchange={save} />
                Translate whatever I copy
              </label>
              <p class="hint">Ctrl+Alt+C still translates a reply you copied in {myLanguage}, while this window is open.</p>
              <button type="button" class="ghost" onclick={clearHistory}>Clear history</button>
            </section>

            <section class="card">
              <h2>API keys</h2>
              <p class="hint">Keys travel with the app. Leave a box empty to keep the saved key.</p>
              <div class="fields">
                <label class="field">
                  Jev key {jevKeySet ? "(saved)" : "(missing)"}
                  <input
                    type="password"
                    bind:value={jevKey}
                    autocomplete="off"
                    placeholder={jevKeySet ? "Saved. Paste a new key to replace it." : "Paste the Jev key"}
                  />
                </label>
                <label class="field">
                  DeepSeek key {deepseekKeySet ? "(saved)" : "(missing)"}
                  <input
                    type="password"
                    bind:value={deepseekKey}
                    autocomplete="off"
                    placeholder={deepseekKeySet ? "Saved. Paste a new key to replace it." : "Paste the DeepSeek key"}
                  />
                </label>
              </div>
              <button type="button" class="primary" disabled={busy} onclick={saveKeys}>Save keys</button>
            </section>
          </div>
        </div>
      {/if}
    {/key}
  </div>
</div>
