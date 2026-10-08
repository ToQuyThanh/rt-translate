<script lang="ts">
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { TONES } from "./lib/prompts";
  import { languageName, type Settings, type Snapshot, type Turn } from "./lib/types";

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
  let reduceMotion = $state(
    typeof window !== "undefined" && window.matchMedia("(prefers-reduced-motion: reduce)").matches,
  );

  const focused = $derived(history.find((turn) => turn.id === focusId) ?? history.at(-1) ?? null);
  const working = $derived(status.endsWith("…"));

  function upsert(turn: Turn) {
    const index = history.findIndex((item) => item.id === turn.id);
    history = index === -1 ? [...history, turn] : history.map((item) => (item.id === turn.id ? turn : item));
    focusId = turn.id;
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

  onMount(() => {
    const stops: Array<() => void> = [];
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
    return () => stops.forEach((stop) => stop());
  });
</script>

<div class="app">
  <header>
    <div>
      <h1>rt-translate</h1>
      <p>
        Copy a reply in {settings.myLanguage || "your language"}, then press Ctrl+Alt+C. The customer language is put on the clipboard.
      </p>
    </div>
    <div class="live">
      <span class="dot" class:busy={working} class:off={!settings.watchClipboard && !working}></span>
      <span>{status}</span>
    </div>
  </header>

  <div class="layout">
    <aside class="panel settings">
      <label class="field">
        My language
        <input
          bind:value={settings.myLanguage}
          placeholder="Vietnamese, English, Français…"
          onblur={save}
        />
      </label>
      <label class="field">
        Customer language
        <input
          bind:value={settings.targetLanguage}
          placeholder="Paste a language, for example English or 日本語"
          onblur={save}
        />
      </label>
      <p class="hint">
        Text in {settings.myLanguage || "your language"} becomes a reply in the customer language. Anything else is translated into {settings.myLanguage || "your language"} so you can read it.
      </p>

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

      <div>
        <div class="tones">
          {#each TONES as tone (tone.id)}
            <button type="button" class:active={toneId === tone.id} onclick={() => useTone(tone.id)}>
              {tone.label}
            </button>
          {/each}
        </div>
      </div>

      <label class="field">
        Tone, as a system prompt
        <textarea
          bind:value={settings.systemPrompt}
          rows="8"
          onblur={() => {
            toneId = "custom";
            save();
          }}
        ></textarea>
      </label>

      <label class="watch">
        <input type="checkbox" bind:checked={settings.watchClipboard} onchange={save} />
        Translate whatever I copy
      </label>

      <div class="keys">
        <p class="hint">API keys travel with the app. Leave a box empty to keep the saved key.</p>
        <label class="field">
          Jev key {jevKeySet ? "(saved)" : "(missing)"}
          <input type="password" bind:value={jevKey} autocomplete="off" placeholder={jevKeySet ? "Saved. Paste a new key to replace it." : "Paste the Jev key"} />
        </label>
        <label class="field">
          DeepSeek key {deepseekKeySet ? "(saved)" : "(missing)"}
          <input type="password" bind:value={deepseekKey} autocomplete="off" placeholder={deepseekKeySet ? "Saved. Paste a new key to replace it." : "Paste the DeepSeek key"} />
        </label>
        <button type="button" class="primary" disabled={busy} onclick={saveKeys}>Save keys</button>
      </div>

      <button type="button" class="ghost" onclick={clearHistory}>Clear history</button>
    </aside>

    <main class="panel stage">
      {#if focused}
        {#key focused.id}
          <section class="card" in:fly={{ y: reduceMotion ? 0 : 10, duration: reduceMotion ? 0 : 220 }}>
            <h2>{focused.origin === "compose" ? "What you wrote" : "Copied text"}</h2>
            <div class="meta">
              <span class="pill">{languageName(focused.detectedLanguage)}</span>
              <span class="pill" class:bad={focused.skipped}>
                {focused.skipped ? "Not a message" : focused.routeKind === "reply" ? `Reply in ${focused.outputLanguage}` : `Meaning in ${focused.outputLanguage}`}
              </span>
              {#if focused.actionConfidence > 0}
                <span class="pill">{Math.round(focused.actionConfidence * 100)}% sure</span>
              {/if}
            </div>
            <div class="source">{focused.source}</div>
          </section>

          <section class="card" in:fade={{ duration: reduceMotion ? 0 : 180 }}>
            <h2>{focused.routeKind === "reply" ? "Paste this reply" : "Meaning"}</h2>
            {#if focused.error}
              <p class="error">{focused.error}</p>
            {:else if focused.translation}
              <div class="reply">{focused.translation}</div>
              <div class="row">
                <button type="button" class="primary" onclick={() => focused?.translation && copyReply(focused.translation)}>
                  Copy reply
                </button>
              </div>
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
        <section class="card">
          <h2>Waiting</h2>
          <p class="empty">Copy a message from a customer, or write below in {settings.myLanguage || "your language"}.</p>
        </section>
      {/if}

      <section class="card">
        <h2>Or write here in {settings.myLanguage || "your language"}</h2>
        <textarea
          bind:value={compose}
          rows="4"
          placeholder="Write the reply in your language. The translation comes out in the customer language, ready to paste."
        ></textarea>
        <div class="row">
          <button type="button" class="primary" disabled={busy || compose.trim().length === 0} onclick={() => translateCompose(false)}>
            Translate this
          </button>
        </div>
      </section>

      <section>
        <h2 class="hint">History, sent with the next translation</h2>
        {#if history.length === 0}
          <p class="empty">No turns yet. History stays until you close the app.</p>
        {:else}
          <div class="history">
            {#each [...history].reverse() as turn (turn.id)}
              <button type="button" onclick={() => (focusId = turn.id)}>
                <strong>{turn.outputLanguage} · {languageName(turn.detectedLanguage)}</strong>
                <span>{turn.translation ?? turn.error ?? turn.source}</span>
              </button>
            {/each}
          </div>
        {/if}
      </section>
    </main>
  </div>
</div>
