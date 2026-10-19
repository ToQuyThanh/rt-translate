<script lang="ts">
  import type { Settings } from "./types";

  let {
    settings = $bindable(),
    jevKey = $bindable(),
    deepseekKey = $bindable(),
    jevKeySet,
    deepseekKeySet,
    busy,
    dirty,
    tones,
    onchange,
    onclear,
  }: {
    settings: Settings;
    jevKey: string;
    deepseekKey: string;
    jevKeySet: boolean;
    deepseekKeySet: boolean;
    busy: boolean;
    dirty: boolean;
    tones: { id: string; label: string; prompt: string }[];
    onchange: () => void;
    onclear: () => void;
  } = $props();

  const directions = [
    { value: "auto", label: "Auto", detail: "My language becomes the reply. Other languages become my language." },
    { value: "customer", label: "Always the customer language", detail: "Every message is written out in the customer language." },
    { value: "mine", label: "Always my language", detail: "Every message is shown in my language so I can read it." },
  ] as const;

  const myLanguage = $derived(settings.myLanguage.trim() || "your language");
  const customerLanguage = $derived(settings.targetLanguage.trim() || "the customer language");
</script>

<div class="config" aria-label="Config">
  <div class="sheet">
    <div class="sheet-head">
      <p class="eyebrow">Languages · direction · tone · keys</p>
      <span class="state" class:dirty>{dirty ? "Unsaved changes · Ctrl + S" : "All saved"}</span>
    </div>

    <div class="columns">
      <section class="panel">
        <div class="head">
          <p class="eyebrow">Languages</p>
        </div>
        <div class="fields stack">
          <label>
            <span>My language</span>
            <input bind:value={settings.myLanguage} placeholder="Vietnamese, English…" oninput={onchange} />
          </label>
          <label>
            <span>Customer language</span>
            <input bind:value={settings.targetLanguage} placeholder="English, 日本語…" oninput={onchange} />
          </label>
        </div>
        <p class="hint">
          Text in {myLanguage} becomes a reply in {customerLanguage}. Anything else is translated into {myLanguage}. Paste a language name in either box.
        </p>
      </section>

      <section class="panel">
        <div class="head">
          <p class="eyebrow">API keys</p>
          <div class="spacer"></div>
          <span class="badge" class:warning={!jevKeySet}>{jevKeySet ? "Jev saved" : "Jev missing"}</span>
          <span class="badge" class:warning={!deepseekKeySet}>{deepseekKeySet ? "DeepSeek saved" : "DeepSeek missing"}</span>
        </div>
        <div class="fields stack">
          <label>
            <span>Jev key</span>
            <input
              type="password"
              bind:value={jevKey}
              autocomplete="off"
              oninput={onchange}
              placeholder={jevKeySet ? "Saved. Paste a new key to replace it." : "Paste the Jev key"}
            />
          </label>
          <label>
            <span>DeepSeek key</span>
            <input
              type="password"
              bind:value={deepseekKey}
              autocomplete="off"
              oninput={onchange}
              placeholder={deepseekKeySet ? "Saved. Paste a new key to replace it." : "Paste the DeepSeek key"}
            />
          </label>
        </div>
        <p class="hint">
          Keys go in keys.env beside the program, never in a tracked file. Leave a box empty to keep the saved key.
        </p>
      </section>

      <section class="panel">
        <div class="head">
          <p class="eyebrow">Direction</p>
        </div>
        <div class="choices">
          {#each directions as option (option.value)}
            <label class:active={settings.direction === option.value}>
              <input
                type="radio"
                bind:group={settings.direction}
                value={option.value}
                onchange={onchange}
              />
              <span class="text">
                <strong>{option.label}</strong>
                <span>{option.detail}</span>
              </span>
            </label>
          {/each}
        </div>

        <div class="divider"></div>

        <div class="head">
          <p class="eyebrow">Watching</p>
        </div>
        <label class="watch" class:on={settings.watchClipboard}>
          <input type="checkbox" bind:checked={settings.watchClipboard} onchange={onchange} />
          <span class="text">
            <strong>Translate whatever I copy</strong>
            <span>Jev reads each copy before DeepSeek sees it, and only a message is translated.</span>
          </span>
        </label>
        <div class="keyline">
          <span class="kbd">Ctrl + Alt + C</span>
          <span class="hint">Sends the copied reply out in {customerLanguage}. Works while this window is open.</span>
        </div>
        <div class="actions">
          <button type="button" class="btn secondary sm" onclick={onclear}>Clear history</button>
        </div>
      </section>

      <section class="panel">
        <div class="head">
          <p class="eyebrow">Tone</p>
        </div>
        <div class="tones">
          {#each tones as tone (tone.id)}
            <button
              type="button"
              class="seg"
              aria-pressed={settings.systemPrompt === tone.prompt}
              onclick={() => {
                settings.systemPrompt = tone.prompt;
                onchange();
              }}
            >
              {tone.label}
            </button>
          {/each}
          <span class="seg-tag" class:on={!tones.some((tone) => tone.prompt === settings.systemPrompt)}>
            {tones.some((tone) => tone.prompt === settings.systemPrompt) ? "preset" : "custom"}
          </span>
        </div>
        <label class="solo">
          <span>System prompt</span>
          <textarea
            rows="3"
            bind:value={settings.systemPrompt}
            oninput={onchange}
          ></textarea>
        </label>
        <p class="hint">The last 8 turns travel with the next request, so pronouns and orders stay in context.</p>
      </section>
    </div>
  </div>
</div>

<style>
  .config {
    display: flex;
    flex: 1;
    min-height: 0;
    min-width: 0;
    padding: 16px;
    overflow: hidden;
  }

  .sheet {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
    min-width: 0;
  }

  .sheet-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    flex: none;
    padding: 0 4px 6px;
  }

  .state {
    flex: none;
    padding-top: 2px;
    font-size: 12px;
    color: var(--text-muted);
  }

  .state.dirty {
    color: var(--warning-text);
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-auto-rows: min-content;
    align-content: start;
    gap: 12px;
    flex: 1;
    padding-bottom: 2px;
    min-height: 0;
    overflow: auto;
    padding-right: 4px;
  }

  .panel {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    padding: 12px 18px;
    background: #fff;
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }

  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }

  .head .spacer {
    flex: 1;
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px;
  }

  .fields.stack {
    grid-template-columns: minmax(0, 1fr);
    gap: 8px;
  }

  .divider {
    height: 1px;
    background: var(--border);
    margin: 0;
  }

  .fields label,
  .solo {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--taupe);
  }

  .fields input,
  .solo textarea {
    width: 100%;
    padding: 8px 12px;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    background: #fff;
    color: var(--text);
    font-size: 14px;
    font-weight: 400;
    letter-spacing: 0;
    text-transform: none;
    outline: none;
  }

  .solo textarea {
    min-height: 72px;
    max-height: 30vh;
    resize: vertical;
    line-height: 1.5;
    font-size: 13px;
  }

  .fields input:focus,
  .solo textarea:focus {
    border-color: var(--navy);
  }

  .choices {
    display: grid;
    gap: 4px;
  }

  .choices label {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 5px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: #fff;
    cursor: pointer;
  }

  .choices label:hover {
    background: var(--warm-50);
  }

  .choices label.active {
    background: var(--navy-50);
    border-color: var(--navy-100);
  }

  .choices input {
    width: 15px;
    height: 15px;
    margin: 2px 0 0;
    flex: none;
    accent-color: var(--navy);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
    font-size: 12px;
    line-height: 1.45;
    color: var(--text-secondary);
  }

  .text strong {
    font-size: 12px;
    font-weight: 600;
    line-height: 1.35;
    color: var(--text);
  }

  .tones {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }

  .seg {
    border: 1px solid var(--border-strong);
    background: #fff;
    color: var(--text-secondary);
    border-radius: var(--radius);
    padding: 6px 14px;
    font-size: 13px;
    font-weight: 600;
    transition: opacity var(--fade) var(--ease);
  }

  .seg:hover {
    background: var(--warm-50);
  }

  .seg[aria-pressed="true"] {
    background: var(--navy);
    border-color: var(--navy);
    color: #fff;
  }

  .seg-tag {
    font-size: 11px;
    color: var(--text-muted);
    letter-spacing: 0.1em;
    text-transform: uppercase;
  }

  .seg-tag.on {
    color: var(--warning-text);
  }

  .watch {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    cursor: pointer;
  }

  .watch.on {
    background: var(--navy-50);
    border-color: var(--navy-100);
  }

  .watch input {
    width: 15px;
    height: 15px;
    margin: 2px 0 0;
    flex: none;
    accent-color: var(--navy);
  }

  .keyline {
    display: flex;
    align-items: baseline;
    gap: 8px;
    flex-wrap: wrap;
  }

  .kbd {
    flex: none;
    font-size: 12px;
    color: var(--navy);
    border: 1px solid var(--border-strong);
    border-radius: var(--radius);
    padding: 2px 8px;
    background: var(--warm-50);
  }

  .keyline .hint {
    flex: 1;
    min-width: 18ch;
  }

  .actions {
    display: flex;
    gap: 8px;
  }

  @media (max-width: 900px) {
    .columns {
      grid-template-columns: minmax(0, 1fr);
    }
  }

  @media (max-width: 640px) {
    .fields {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
