<script lang="ts">
  import type { Snippet } from "svelte";
  import { Tween } from "svelte/motion";
  import { cubicOut } from "svelte/easing";
  import TextBlock from "./TextBlock.svelte";

  let {
    text,
    reduceMotion,
    children,
  }: {
    text: string;
    reduceMotion: boolean;
    children?: Snippet;
  } = $props();

  const y = new Tween(0, { duration: 240, easing: cubicOut });
  const opacity = new Tween(1, { duration: 240, easing: cubicOut });

  $effect(() => {
    text;
    if (reduceMotion) {
      y.set(0, { duration: 0 });
      opacity.set(1, { duration: 0 });
      return;
    }
    y.set(12, { duration: 0 });
    opacity.set(0, { duration: 0 });
    const frame = requestAnimationFrame(() => {
      y.set(0);
      opacity.set(1);
    });
    return () => cancelAnimationFrame(frame);
  });
</script>

<div class="reveal" style:opacity={opacity.current} style:transform="translateY({y.current}px)">
  <TextBlock {text} class="reply" />
  {@render children?.()}
</div>
